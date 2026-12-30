//! How much Swell asks of the computer. On a slow one it draws less often and leaves out what only decorates.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

static CALM: AtomicBool = AtomicBool::new(false);

/// The time between two pictures when it goes easy: 30 a second.
pub const EASY: Duration = Duration::from_millis(32);
/// A picture that takes longer than this misses more than one turn of the screen.
const SLOW: Duration = Duration::from_millis(28);
/// So many more slow pictures than quick ones, about half a second of them, and the computer can't keep up.
const ENOUGH: u32 = 14;

/// Whether to go easy on this computer right now.
pub fn calm() -> bool {
    CALM.load(Relaxed)
}

/// Whether Windows saves the battery.
pub fn saving() -> bool {
    let mut power = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut power).is_ok() && power.SystemStatusFlag == 1 }
}

/// Watches how long the pictures take. It starts anew each time the flyout opens, because a computer can also be busy only for a while.
#[derive(Default)]
pub struct Pace {
    slow: u32,
}

impl Pace {
    /// `weak`: known to be slow before anything is drawn.
    pub fn start(weak: bool) -> Self {
        CALM.store(weak, Relaxed);
        Self::default()
    }

    pub fn saw(&mut self, took: Duration) {
        if self.count(took) {
            CALM.store(true, Relaxed);
        }
    }

    /// True once it is too much.
    fn count(&mut self, took: Duration) -> bool {
        self.slow = if took > SLOW { self.slow + 1 } else { self.slow.saturating_sub(1) };
        self.slow >= ENOUGH
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(pictures: impl IntoIterator<Item = u64>) -> bool {
        let mut pace = Pace::default();
        pictures.into_iter().any(|ms| pace.count(Duration::from_millis(ms)))
    }

    #[test]
    fn only_a_computer_that_stays_slow_is_spared() {
        assert!(after([45; 14]), "a slow one");
        assert!(after([45, 45, 45, 16].repeat(8)), "a slow one with a quick picture now and then");
        assert!(!after([16; 500]), "60 pictures a second");
        assert!(!after([200, 90, 60].into_iter().chain([16; 100])), "a slow start");
        assert!(!after([16, 45].repeat(200)), "every other one late");
    }
}
