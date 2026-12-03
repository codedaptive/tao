//! `NULL_DEVICE`: the platform's null device as a `&str`.

use crate::null_device::null_device;

/// The null device as a `&str`, for a caller that needs a path rather than a literal.
pub(crate) const NULL_DEVICE: &str = null_device!();
