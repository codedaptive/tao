// codechi:test zut
//! Unit tests for null_device.rs: the null device literal on the platform the test runs on.

use crate::null_device::null_device;

#[cfg(not(windows))]
const WANT: &str = "/dev/null";
#[cfg(windows)]
const WANT: &str = "nul";

#[test]
fn null_device_is_the_platforms() {
    assert_eq!(null_device!(), WANT);
    assert_eq!(concat!("--config=", null_device!()), format!("--config={WANT}"));
}
