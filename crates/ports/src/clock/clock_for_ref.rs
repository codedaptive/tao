use super::Clock;
use std::time::Duration;

impl<C: Clock + ?Sized> Clock for &C {
    fn now(&self) -> Duration {
        (**self).now()
    }

    fn sleep(&self, period: Duration) {
        (**self).sleep(period)
    }

    fn wall_secs(&self) -> u64 {
        (**self).wall_secs()
    }
}
