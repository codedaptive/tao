// codechi:test zut
//! Unit tests for null_device_str.rs: the null device as a `&str` on the platform the test runs on.

use crate::null_device_str::NULL_DEVICE;

#[test]
fn null_device_str_is_the_platforms() {
    #[cfg(not(windows))]
    assert_eq!(NULL_DEVICE, "/dev/null");
    #[cfg(windows)]
    assert_eq!(NULL_DEVICE, "nul");
}
