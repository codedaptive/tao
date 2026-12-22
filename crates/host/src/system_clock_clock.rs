use crate::wall_secs_at::wall_secs_at;
use crate::SystemClock;
use ports::Clock;
use std::time::{Duration, SystemTime};

impl Clock for SystemClock {
    fn now(&self) -> Duration {
        self.0.elapsed()
    }

    fn sleep(&self, period: Duration) {
        std::thread::sleep(period);
    }

    fn wall_secs(&self) -> u64 {
        wall_secs_at(SystemTime::now())
    }
}
