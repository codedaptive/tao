use crate::system_clock::SystemClock;
use std::time::Instant;

impl Default for SystemClock {
    fn default() -> Self {
        Self(Instant::now())
    }
}
