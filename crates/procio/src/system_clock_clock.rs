use crate::system_clock::SystemClock;
use ports::Clock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

impl Clock for SystemClock {
    fn now(&self) -> Duration {
        self.0.elapsed()
    }

    fn sleep(&self, period: Duration) {
        std::thread::sleep(period);
    }

    fn wall_secs(&self) -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
    }
}
