//! `ApprovalsBy::name`: the word the rule file writes for each way.

use super::ApprovalsBy;

impl ApprovalsBy {
    /// The `by` word as the rule file writes it: "author" or "signature".
    pub fn name(self) -> &'static str {
        match self {
            ApprovalsBy::Author => "author",
            ApprovalsBy::Signature => "signature",
        }
    }
}
