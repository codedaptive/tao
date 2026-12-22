use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) fn wall_secs_at(now: SystemTime) -> u64 {
    now.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}
