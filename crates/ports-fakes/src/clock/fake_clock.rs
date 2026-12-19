use std::cell::Cell;
use std::time::Duration;

pub struct FakeClock {
    pub(super) now: Cell<Duration>,
    pub(super) origin: Cell<u64>,
}
