//! `covers_exception`: whether a base exception covers a later one.

use crate::Exception;

/// A base exception covers a later one with the same rule and path when its `what` is None or the same.
pub(super) fn covers_exception(earlier: &Exception, later: &Exception) -> bool {
    earlier.rule == later.rule && earlier.path == later.path && (earlier.what.is_none() || earlier.what == later.what)
}
