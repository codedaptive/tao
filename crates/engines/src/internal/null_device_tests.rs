//! ZUT for null_device.rs: the null device on the platform the test runs on, as the macro and as the constant.

use crate::null_device::{null_device, NULL_DEVICE};

#[cfg(not(windows))]
const WANT: &str = "/dev/null";
#[cfg(windows)]
const WANT: &str = "nul";

#[test]
fn null_device_is_the_platforms() {
    assert_eq!((null_device!(), NULL_DEVICE), (WANT, WANT));
    assert_eq!(concat!("--config=", null_device!()), format!("--config={WANT}"));
}
