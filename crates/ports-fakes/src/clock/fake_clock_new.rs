use super::FakeClock;
use std::cell::Cell;
use std::time::Duration;

impl FakeClock {
    pub fn new(wall_secs: u64) -> FakeClock {
        FakeClock { now: Cell::new(Duration::ZERO), origin: Cell::new(wall_secs) }
    }
}
