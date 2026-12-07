//! `base_usage_error`: a usage error met while reading the rule file at a `--base` revision, as a `BaseError`.

use super::base_error::BaseError;
use crate::UsageError;

/// `BaseError::Usage` carrying `what` went wrong and the `fix`, both as given.
pub(super) fn base_usage_error(what: String, fix: String) -> BaseError {
    BaseError::Usage(UsageError { what, fix })
}
