use crate::{
    ApprovalsReport, BaseMode, Counts, CoversNothing, EngineVersion, Expired, Failed, NotApplicable, NotAvailable,
    OverrideInForce, RuleCount, RuleRecord, SettingsSilencer, Silenced, Skipped, Uncertain, Unverified,
};
use crate::Oid;
use rules::Finding;
use serde::{Serialize, Serializer};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Report {
    pub findings: Vec<Finding>,
    pub silenced: Vec<Silenced>,
    pub exceptions_in_force: usize,
    pub not_available: Vec<NotAvailable>,
    pub failed: Vec<Failed>,
    pub skipped: Vec<Skipped>,
    pub uncertain: Vec<Uncertain>,
    pub overrides_in_force: Vec<OverrideInForce>,
    #[serde(serialize_with = "oid_text", skip_serializing_if = "Option::is_none")]
    pub base: Option<Oid>,
    pub base_mode: Option<BaseMode>,
    pub covers_nothing: Vec<CoversNothing>,
    pub not_applicable: Vec<NotApplicable>,
    pub expired: Vec<Expired>,
    pub unverified: Vec<Unverified>,
    pub approvals: ApprovalsReport,
    pub date: String,
    pub silenced_by_rule: Vec<RuleCount>,
    pub engines: Vec<EngineVersion>,
    pub settings_silenced: Vec<SettingsSilencer>,
    pub counts: Counts,
    #[serde(skip)]
    pub record: Vec<RuleRecord>,
}

/// The id's hex text: `Oid` has no `Serialize`.
fn oid_text<S: Serializer>(base: &Option<Oid>, serializer: S) -> Result<S::Ok, S::Error> {
    match base {
        Some(oid) => serializer.serialize_str(oid.as_str()),
        None => serializer.serialize_none(),
    }
}
