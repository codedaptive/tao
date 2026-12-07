//! `StateFacts`: what `cctao state` found under the home folder, as plain data for `state_text` and `state_json`.
//! Data only, with no behaviour; covered by state_text_tests.rs and state_json_tests.rs.

use super::KeptFacts;
use crate::home_files::StateBound;

/// The facts `cctao state` prints: the variable that names the home folder (`home_var`, for the no-home line), the
/// bound `cctao check` keeps to, and what is kept under the home folder (`kept`, None when there is no home folder).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StateFacts {
    pub home_var: &'static str,
    pub bound: StateBound,
    pub kept: Option<KeptFacts>,
}
