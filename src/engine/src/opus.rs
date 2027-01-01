//! Simple Voice Chat audio uses 20 ms mono frames at 48 kHz.
//! Use the portable libopus port so the game needs no system codec install.
use opurs::{Application, Channels, SampleRate, Input};

pub const SAMPLE_RATE: u32 = 48_000;
pub const FRAME: usize = 960;
pub const APPLICATION_VOIP: i32 = Application::Voip as i32;
pub const APPLICATION_AUDIO: i32 = Application::Audio as i32;
pub const APPLICATION_RESTRICTED_LOWDELAY: i32 = Application::RestrictedLowDelay as i32;

pub fn check() -> Result<(), String> {
    Decoder::new().map(drop)
}

pub struct Encoder {
    codec: opurs::Encoder,
    max_bytes: usize,
}

impl Encoder {
    pub fn new(application: i32, max_bytes: usize) -> Result<Self, String> {
        let mode = match application {
            APPLICATION_VOIP => Application::Voip,
            APPLICATION_AUDIO => Application::Audio,
            APPLICATION_RESTRICTED_LOWDELAY => Application::RestrictedLowDelay,
            _ => return Err("Unknown voice application".into()),
        };
        let codec = opurs::Encoder::new(SampleRate::Hz48000, Channels::Mono, mode)
            .map_err(|e| e.to_string())?;
        Ok(Self { codec, max_bytes: max_bytes.clamp(64, 1275) })
    }

    pub fn encode(&mut self, frame: &[i16; FRAME]) -> Result<Vec<u8>, String> {
        let mut packet = vec![0; self.max_bytes];
        let n = self.codec.encode(frame, &mut packet).map_err(|e| e.to_string())?;
        packet.truncate(n);
        Ok(packet)
    }

    pub fn reset(&mut self) {
        self.codec.reset();
    }
}

pub struct Decoder(opurs::Decoder);

impl Decoder {
    pub fn new() -> Result<Self, String> {
        opurs::Decoder::new(SampleRate::Hz48000, Channels::Mono).map(Self).map_err(|e| e.to_string())
    }

    pub fn decode(&mut self, packet: Option<&[u8]>, fec: bool) -> Vec<i16> {
        let mut pcm = vec![0; FRAME];
        let input = match packet {
            Some(bytes) if fec => Input::Fec(bytes),
            Some(bytes) => Input::Packet(bytes),
            None => Input::Lost,
        };
        let n = self.0.decode(input, &mut pcm).unwrap_or(0);
        pcm[n..].fill(0);
        pcm
    }

    pub fn reset(&mut self) {
        self.0.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_survives_encoding() {
        check().unwrap();
        let mut enc = Encoder::new(APPLICATION_VOIP, 1275).unwrap();
        let mut dec = Decoder::new().unwrap();
        let mut last = Vec::new();
        for f in 0..10 {
            let frame: [i16; FRAME] = std::array::from_fn(|i| {
                let t = (f * FRAME + i) as f32 / SAMPLE_RATE as f32;
                ((t * 440.0 * std::f32::consts::TAU).sin() * 8000.0) as i16
            });
            let packet = enc.encode(&frame).unwrap();
            assert!(!packet.is_empty() && packet.len() <= 1275);
            last = dec.decode(Some(&packet), false);
        }
        let peak = last.iter().map(|s| s.unsigned_abs()).max().unwrap();
        assert!(peak > 4000, "peak {peak}");
        assert_eq!(dec.decode(None, false).len(), FRAME);
    }
}
