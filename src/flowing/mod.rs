//! Flowing Capes: player capes as one piece of cloth.
//!
//! The game works out where the cape hangs (crouching, armour, custom models); [`netz`] reads the
//! shoulder edge from that box, [`tuch`] simulates the cloth below it and [`netz`] builds the
//! faces again, bent along the cloth.
pub mod netz;
pub mod tuch;

use std::cell::RefCell;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wahl {
    pub an: bool,
    pub blockig: bool,
    pub wind: u32,
    pub schwere: f64,
    pub hoehe: f64,
    pub schwung: f64,
}
impl Default for Wahl {
    fn default() -> Self {
        Self { an: true, blockig: false, wind: 1, schwere: 1.0, hoehe: 6.0, schwung: 1.0 }
    }
}
impl Wahl {
    // WaveyCapes CapeHolder applies the water adjustment once per wearer.
    pub fn in_water(mut self, wet: bool) -> Self {
        if wet {
            self.schwere *= 0.1;
            self.hoehe *= 2.0;
        }
        self
    }
}
pub fn wahl() -> Wahl {
    use crate::features::{enabled, number};
    Wahl {
        an: enabled("flowing_capes"),
        blockig: number("cape_style") == 1,
        wind: number("cape_wind") as u32,
        schwere: number("cape_gravity") as f64 / 100.0,
        hoehe: number("cape_height") as f64,
        schwung: number("cape_movement") as f64 / 100.0,
    }
}
static TUECHER: LazyLock<Mutex<tuch::Tuecher>> = LazyLock::new(Default::default);
pub fn tuecher() -> MutexGuard<'static, tuch::Tuecher> {
    TUECHER.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Where a cape under construction starts: its vertices' number, who wears it, and whether another
/// building of it ran inside this one (an older cape mod asks the game again from within).
struct Bau {
    ab: usize,
    wer: (u32, usize),
    innen: bool,
}
thread_local!(static STAPEL: RefCell<Vec<Bau>> = const { RefCell::new(Vec::new()) });
/// The game starts to build `wer`'s cape behind `ab` vertices.
pub fn beginnt(ab: usize, wer: (u32, usize)) {
    STAPEL.with_borrow_mut(|s| {
        // Only the same cape can be inside; anything else is left over from a build that broke off.
        if s.last().is_some_and(|b| b.wer != wer) || s.len() > 8 {
            s.clear();
        }
        if let Some(b) = s.last_mut() {
            b.innen = true;
        }
        s.push(Bau { ab, wer, innen: false });
    });
}
/// It is built: where it starts, for the innermost building alone. A mod around it that cuts the cape
/// finer comes after.
pub fn fertig() -> Option<usize> {
    STAPEL.with_borrow_mut(|s| s.pop().filter(|b| !b.innen).map(|b| b.ab))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nur_innen_und_nichts_bleibt_haengen() {
        beginnt(4, (1, 9));
        beginnt(4, (1, 9));
        assert_eq!((fertig(), fertig(), fertig()), (Some(4), None, None));
        beginnt(4, (1, 9));
        beginnt(7, (2, 9));
        assert_eq!((fertig(), fertig()), (Some(7), None));
    }
}
