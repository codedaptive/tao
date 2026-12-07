//! `absent_at_base`: a rule file's check at a base where the rule file's folder does not exist.

use crate::types::CheckedRules;
use crate::unrun::unrun;
use rules::{RuleFile, RuleOutcome};

/// The rule file's folder is absent in the base, so there is nothing to check there: every rule of `file` is findings,
/// none, never `Failed`, with no engine run (`unrun`). Kept in one function so a different answer from the designer
/// is a one-line change.
pub(crate) fn absent_at_base(file: &RuleFile) -> CheckedRules {
    unrun(file, &|_| RuleOutcome::Findings(Vec::new()))
}
