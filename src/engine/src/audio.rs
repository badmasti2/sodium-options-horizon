//! The sound card: the microphone feeds 48 kHz mono samples to the mic
//! thread, the speakers pull from the mixer. cpal's streams live on a thread
//! of their own, as they aren't `Send` everywhere.
use crate::mix::{Mixer, Resampler};
use crate::net::{HANG_UP, Shared};
use crate::opus::SAMPLE_RATE;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, SizedSample, Stream, StreamConfig, StreamError, SupportedStreamConfig};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

/// Microphone samples waiting for the mic thread; a second at most.
#[derive(Default)]
pub struct MicQueue {
    pub samples: Mutex<VecDeque<f32>>,
    pub ready: Condvar,
}

impl MicQueue {
    pub fn push(&self, samples: &[f32]) {
        let mut q = self.samples.lock().unwrap();
        q.extend(samples);
        let excess = q.len().saturating_sub(SAMPLE_RATE as usize);
        q.drain(..excess);
        drop(q);
        self.ready.notify_one();
    }
}

/// What opened, for the HUD and `/vc status`.
#[derive(Clone, Debug)]
pub struct Devices {
    pub input: Result<String, String>,
    pub output: Result<String, String>,
}

impl Default for Devices {
    fn default() -> Self {
        Self { input: Err("not open".into()), output: Err("not open".into()) }
    }
}

pub struct AudioIo {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl AudioIo {
    pub fn start(
        shared: Arc<Shared>,
        mixer: Arc<Mutex<Mixer>>,
        mic: Arc<MicQueue>,
        devices: Arc<Mutex<Devices>>,
        selection: [String; 2],
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = std::thread::Builder::new()
            .name("voicechat-audio".into())
            .spawn(move || {
                let host = cpal::default_host();
                let (output, out_info) = match open_output(&host, mixer, &devices, &selection[1]) {
                    Ok((s, name)) => (Some(s), Ok(name)),
                    Err(e) => (None, Err(e)),
                };
                let (input, in_info) = match open_input(&host, mic, &devices, &selection[0]) {
                    Ok((s, name)) => (Some(s), Ok(name)),
                    Err(e) => (None, Err(e)),
                };
                *devices.lock().unwrap() = Devices { input: in_info, output: out_info };
                while !flag.load(Ordering::Relaxed) && shared.alive(HANG_UP) {
                    std::thread::sleep(Duration::from_millis(50));
                }
                drop(input);
                drop(output);
                *devices.lock().unwrap() = Devices::default();
            })
            .ok();
        Self { stop, thread }
    }

    /// Whether the devices closed by themselves, as the game stopped ticking.
    pub fn closed(&self) -> bool {
        self.thread.as_ref().is_some_and(JoinHandle::is_finished)
    }
}

/// A stream's errors: a device that went away is shown where its name was.
fn lost(
    devices: &Arc<Mutex<Devices>>,
    side: fn(&mut Devices) -> &mut Result<String, String>,
) -> impl FnMut(StreamError) + Send + 'static {
    let devices = devices.clone();
    move |e| {
        if matches!(e, StreamError::DeviceNotAvailable) {
            *side(&mut devices.lock().unwrap()) = Err("disconnected".into());
        }
    }
}

impl Drop for AudioIo {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// The device's config at 48 kHz when it has one, else its own rate.
fn choose(configs: Vec<cpal::SupportedStreamConfigRange>, default: Option<SupportedStreamConfig>) -> Option<SupportedStreamConfig> {
    let usable = |f: SampleFormat| matches!(f, SampleFormat::F32 | SampleFormat::I16 | SampleFormat::I32 | SampleFormat::U16);
    let at_48k = |c: &cpal::SupportedStreamConfigRange| {
        c.min_sample_rate().0 <= SAMPLE_RATE && SAMPLE_RATE <= c.max_sample_rate().0 && usable(c.sample_format())
    };
    let mut best: Vec<_> = configs.into_iter().filter(at_48k).collect();
    // Fewer channels and float samples first.
    best.sort_by_key(|c| (c.channels(), c.sample_format() != SampleFormat::F32));
    best.into_iter()
        .next()
        .map(|c| c.with_sample_rate(cpal::SampleRate(SAMPLE_RATE)))
        .or(default.filter(|d| usable(d.sample_format())))
}

fn open_output(
    host: &cpal::Host,
    mixer: Arc<Mutex<Mixer>>,
    devices: &Arc<Mutex<Devices>>,
    name: &str,
) -> Result<(Stream, String), String> {
    let device = device(host, false, name)?;
    let name = device.name().unwrap_or_else(|_| "speakers".into());
    let configs = device.supported_output_configs().map(|c| c.collect()).unwrap_or_default();
    let supported = choose(configs, device.default_output_config().ok()).ok_or("no usable speaker format")?;
    let config: StreamConfig = supported.config();
    let stream = match supported.sample_format() {
        SampleFormat::F32 => output::<f32>(&device, &config, mixer, devices, |v| v),
        SampleFormat::I16 => output::<i16>(&device, &config, mixer, devices, |v| (v * 32767.0) as i16),
        SampleFormat::I32 => output::<i32>(&device, &config, mixer, devices, |v| (v as f64 * 2147483647.0) as i32),
        SampleFormat::U16 => output::<u16>(&device, &config, mixer, devices, |v| ((v + 1.0) * 32767.5) as u16),
        _ => return Err("no usable speaker format".into()),
    }?;
    stream.play().map_err(|e| e.to_string())?;
    Ok((stream, name))
}

fn output<T: SizedSample + Send + 'static>(
    device: &cpal::Device,
    config: &StreamConfig,
    mixer: Arc<Mutex<Mixer>>,
    devices: &Arc<Mutex<Devices>>,
    convert: fn(f32) -> T,
) -> Result<Stream, String> {
    let channels = config.channels as usize;
    let rate = config.sample_rate.0;
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _| {
                let mut m = mixer.lock().unwrap();
                let mode = WIDTH.load(Ordering::Relaxed);
                for frame in data.chunks_mut(channels) {
                    let [l, r] = m.sample(rate);
                    let [l, r] = stereo(l, r, mode);
                    match frame.len() {
                        1 => frame[0] = convert((l + r) * 0.5),
                        _ => {
                            frame[0] = convert(l);
                            frame[1] = convert(r);
                            for s in &mut frame[2..] {
                                *s = convert(0.0);
                            }
                        }
                    }
                }
            },
            lost(devices, |d| &mut d.output),
            None,
        )
        .map_err(|e| e.to_string())
}

fn open_input(
    host: &cpal::Host,
    mic: Arc<MicQueue>,
    devices: &Arc<Mutex<Devices>>,
    name: &str,
) -> Result<(Stream, String), String> {
    let device = device(host, true, name)?;
    let name = device.name().unwrap_or_else(|_| "microphone".into());
    let configs = device.supported_input_configs().map(|c| c.collect()).unwrap_or_default();
    let supported = choose(configs, device.default_input_config().ok()).ok_or("no usable microphone format")?;
    let config: StreamConfig = supported.config();
    let stream = match supported.sample_format() {
        SampleFormat::F32 => input::<f32>(&device, &config, mic, devices, |v| v),
        SampleFormat::I16 => input::<i16>(&device, &config, mic, devices, |v| v as f32 / 32768.0),
        SampleFormat::I32 => input::<i32>(&device, &config, mic, devices, |v| (v as f64 / 2147483648.0) as f32),
        SampleFormat::U16 => input::<u16>(&device, &config, mic, devices, |v| v as f32 / 32768.0 - 1.0),
        _ => return Err("no usable microphone format".into()),
    }?;
    stream.play().map_err(|e| e.to_string())?;
    Ok((stream, name))
}

fn input<T: SizedSample + Send + 'static>(
    device: &cpal::Device,
    config: &StreamConfig,
    mic: Arc<MicQueue>,
    devices: &Arc<Mutex<Devices>>,
    convert: fn(T) -> f32,
) -> Result<Stream, String> {
    let channels = config.channels as usize;
    let mut resampler = Resampler::new(config.sample_rate.0);
    let mut mono = Vec::new();
    device
        .build_input_stream(
            config,
            move |data: &[T], _| {
                mono.clear();
                for frame in data.chunks(channels) {
                    let sum: f32 = frame.iter().map(|s| convert(*s)).sum();
                    resampler.push(sum / frame.len() as f32, &mut mono);
                }
                mic.push(&mono);
            },
            lost(devices, |d| &mut d.input),
            None,
        )
        .map_err(|e| e.to_string())
}

// Only the output stage changes stereo width. Packet handling, attenuation,
// stream gains and the pan law in the shared mixer remain identical.
pub static WIDTH: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
fn stereo(mut l: f32, mut r: f32, mode: u8) -> [f32; 2] {
    if mode != 0 {
        let mean = (l + r) * 0.5;
        let width = if mode == 1 { 0.5 } else { 0. };
        l = mean + (l - mean) * width;
        r = mean + (r - mean) * width
    }
    [l, r]
}

pub fn names(input: bool) -> Vec<String> {
    let host = cpal::default_host();
    let mut list = vec![String::new()];
    let devices = if input { host.input_devices() } else { host.output_devices() };
    if let Ok(ds) = devices {
        for d in ds {
            if let Ok(s) = d.name()
                && s.len() <= 1024
                && !list.contains(&s)
            {
                list.push(s)
            }
        }
    }
    list
}
fn device(host: &cpal::Host, input: bool, name: &str) -> Result<cpal::Device, String> {
    if name.is_empty() {
        return if input { host.default_input_device() } else { host.default_output_device() }
            .ok_or_else(|| if input { "no microphone".into() } else { "no speakers".into() });
    }
    let mut iter = if input { host.input_devices() } else { host.output_devices() }.map_err(|e| e.to_string())?;
    // Never silently switch to a different microphone after a device disappears.
    iter.find(|d| d.name().as_deref() == Ok(name)).ok_or_else(|| "Selected device unavailable".into())
}

/// A local test uses its own sample queue and mixer. No test samples can enter
/// the session queue. No device is opened until the user presses Test.
pub struct Preview {
    _streams: AudioIo,
    pub devices: Arc<Mutex<Devices>>,
    pub level: Arc<std::sync::atomic::AtomicU32>,
    pub gain: Arc<std::sync::atomic::AtomicU32>,
}
impl Preview {
    pub fn start(input: Option<String>, output: String, gain: f32) -> Self {
        let devices = Arc::new(Mutex::new(Devices::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let level = Arc::new(std::sync::atomic::AtomicU32::new((-127f32).to_bits()));
        let gain = Arc::new(std::sync::atomic::AtomicU32::new(gain.to_bits()));
        let (io, db, amp) = (devices.clone(), level.clone(), gain.clone());
        let thread = std::thread::Builder::new()
            .name("voicechat-local-test".into())
            .spawn(move || {
                let host = cpal::default_host();
                let mixer = Arc::new(Mutex::new(Mixer::default()));
                let out = open_output(&host, mixer.clone(), &io, &output);
                let _out = match out {
                    Ok((stream, name)) => {
                        io.lock().unwrap().output = Ok(name);
                        stream
                    }
                    Err(e) => {
                        io.lock().unwrap().output = Err(e);
                        return;
                    }
                };
                let Some(name) = input else {
                    for i in 0..12 {
                        if flag.load(Ordering::Relaxed) {
                            return;
                        }
                        let pcm = (0..960)
                            .map(|j| {
                                let t = (i * 960 + j) as f32 / 48000.;
                                0.09 * (t * 440. * std::f32::consts::TAU).sin() * (1. - t / 0.24)
                            })
                            .collect();
                        mixer.lock().unwrap().push(1, crate::mix::Frame { positional:false, pcm, gain: [1., 1.] });
                    }
                    mixer.lock().unwrap().end(1);
                    for _ in 0..40 {
                        if flag.load(Ordering::Relaxed) {
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(10))
                    }
                    return;
                };
                let mic = Arc::new(MicQueue::default());
                let _in = match open_input(&host, mic.clone(), &io, &name) {
                    Ok((stream, name)) => {
                        io.lock().unwrap().input = Ok(name);
                        stream
                    }
                    Err(e) => {
                        io.lock().unwrap().input = Err(e);
                        return;
                    }
                };
                while !flag.load(Ordering::Relaxed) {
                    let mut q = mic.samples.lock().unwrap();
                    if q.len() < 960 {
                        drop(mic.ready.wait_timeout(q, Duration::from_millis(25)));
                        continue;
                    }
                    let mult = f32::from_bits(amp.load(Ordering::Relaxed));
                    let pcm: Vec<_> = q.drain(..960).map(|v| (v * mult).clamp(-1., 1.)).collect();
                    drop(q);
                    let power = pcm.iter().map(|x| x * x).sum::<f32>() / 960.;
                    db.store((10. * power.log10()).max(-127.).to_bits(), Ordering::Relaxed);
                    mixer.lock().unwrap().push(1, crate::mix::Frame { positional:false, pcm, gain: [0.5, 0.5] });
                }
            })
            .ok();
        Self { _streams: AudioIo { stop, thread }, devices, level, gain }
    }
    pub fn error(&self) -> Option<String> {
        let d = self.devices.lock().unwrap();
        for (k, v) in [("Microphone", &d.input), ("Speaker", &d.output)] {
            if let Err(e) = v
                && e != "not open"
            {
                return Some(format!("{k}: {e}"));
            }
        }
        if self._streams.thread.is_none() {
            return Some("Playback unavailable".into());
        }
        None
    }
    pub fn done(&self) -> bool {
        self._streams.closed() || self.error().is_some()
    }
}
#[cfg(test)]
mod ui_audio_tests {
    #[test]
    fn width_keeps_the_center_and_default_samples() {
        assert_eq!(super::stereo(-0.3, 0.74, 0), [-0.3, 0.74]);
        assert_eq!(super::stereo(1., 0., 1), [0.75, 0.25]);
        assert_eq!(super::stereo(1., 0., 2), [0.5, 0.5]);
        for m in 0..3 {
            assert_eq!(super::stereo(0.5, 0.5, m), [0.5, 0.5]);
        }
    }
}
