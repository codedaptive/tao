//! report: the report and its counts; new violations only, against a base commit.

mod base;
mod build;
mod error;
mod exceptions;
mod oids;
mod record;
mod types;

#[cfg(test)]
mod test_json;

pub use base::{change_rule_ids, fold_added_files, keep_added, keep_caused};
pub use build::{
    build_report_compared, build_report_compared_checked, build_report_with_no_files,
    build_report_with_no_files_checked, out_of_play, render_text, Report,
};
pub use error::ReportError;
pub use exceptions::{split_by_exceptions, utc_date};
pub use oids::Oid;
pub use record::set_aside_why;
pub use types::{
    ApprovalCheck, ApprovalsReport, BaseMode, Counts, CoversNothing, EngineVersion, Expired, Failed, NotApplicable,
    NotAvailable, RecordFinding, RuleCount, RuleRecord, RuleState, SettingsSilencer, SettingsSource, Silenced,
    Unverified,
};
