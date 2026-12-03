//! `Unverified`: an exception whose approval cli checked and did not verify.

use rules::RelPath;
use serde::Serialize;

/// An exception cli checked and did not verify: it silences nothing. Serialized with its fields in this order, `what`
/// as null when None.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Unverified {
    pub rule: String,
    pub path: RelPath,
    pub what: Option<String>,
    /// The exception's last day, as "YYYY-MM-DD"; "" when it has none.
    pub expires: String,
    pub reason: String,
    pub approved: String,
    /// The verdict's why: what the check found.
    pub why: String,
}
