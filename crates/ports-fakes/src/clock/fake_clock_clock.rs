use super::FakeClock;
use ports::Clock;
use std::time::Duration;

impl Clock for FakeClock {
    fn now(&self) -> Duration {
        self.now.get()
    }

    fn sleep(&self, period: Duration) {
        self.now.set(self.now() + period);
    }

    fn wall_secs(&self) -> u64 {
        self.origin.get() + self.now().as_secs()
    }
}
