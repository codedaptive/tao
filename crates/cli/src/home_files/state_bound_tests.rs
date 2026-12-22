// codechi:test zut
//! Unit tests for StateBound: the default bound the spec names.

use super::StateBound;

#[test]
fn state_bound_default_is_16_mib_per_file_and_30_idle_days() {
    assert_eq!(
        StateBound::DEFAULT,
        StateBound { log_bytes: 16_777_216, keys_bytes: 16_777_216, keys_idle_secs: 2_592_000 }
    );
}
