use std::time::Duration;

pub trait Clock {
    fn now(&self) -> Duration;
    fn sleep(&self, period: Duration);
    fn wall_secs(&self) -> u64;
}
