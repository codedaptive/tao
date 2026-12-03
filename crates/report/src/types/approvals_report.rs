//! `ApprovalsReport`: the report's `approvals`, how approvals were judged on this run.

use rules::ApprovalsBy;
use serde::{Serialize, Serializer};

/// The governing `[approvals]` `by` and whether cli checked approvals on this run. Serialized as
/// `{"by": "author"|"signature"|null, "checked": bool}`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct ApprovalsReport {
    #[serde(serialize_with = "by_name")]
    pub by: Option<ApprovalsBy>,
    pub checked: bool,
}

/// The `by` word as the rule file writes it (`ApprovalsBy::name`): `ApprovalsBy` has no `Serialize`.
fn by_name<S: Serializer>(by: &Option<ApprovalsBy>, serializer: S) -> Result<S::Ok, S::Error> {
    match by {
        Some(by) => serializer.serialize_str(by.name()),
        None => serializer.serialize_none(),
    }
}
