// codechi:test zut
use crate::wall_secs_at::wall_secs_at;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn wall_secs_at_clamps_before_epoch() {
    for (now, expected) in [
        (UNIX_EPOCH - Duration::from_secs(1), 0),
        (UNIX_EPOCH + Duration::from_secs(90), 90),
    ] {
        assert_eq!(wall_secs_at(now), expected, "{now:?}");
    }
}
