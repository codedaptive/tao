// codechi:test zit
//! Unit tests for base_usage_error.rs: the what and fix given come back inside `BaseError::Usage` as written.

use super::base_error::BaseError;
use super::base_usage_error::base_usage_error;
use crate::UsageError;

#[test]
fn base_usage_error_carries_what_and_fix_as_written() {
    let got = base_usage_error("base 'v9' does not name a commit".to_string(), "Pass a commit.".to_string());
    let want = BaseError::Usage(UsageError {
        what: "base 'v9' does not name a commit".to_string(),
        fix: "Pass a commit.".to_string(),
    });
    assert_eq!(got, want);
}
