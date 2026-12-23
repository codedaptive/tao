use crate::SystemClock;
use std::time::Instant;

impl SystemClock {
    pub fn new() -> Self {
        Self(Instant::now())
    }
}
