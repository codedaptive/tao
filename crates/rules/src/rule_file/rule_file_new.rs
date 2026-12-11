//! `RuleFile::new`: an empty rule file built in code.

use super::RuleFile;
use crate::SettingsWin;
use std::path::PathBuf;

impl RuleFile {
    /// A rule file whose paths are relative to `folder`, with no kits, no owner, no rules, no exceptions, no approvals
    /// table, no baseline sets taken, no retired ids, no not-applicable rules and `settings_win` Project. A caller
    /// fills the fields it needs on the result.
    pub fn new(folder: PathBuf) -> RuleFile {
        RuleFile {
            folder,
            kits: Vec::new(),
            owner: None,
            rules: Vec::new(),
            exceptions: Vec::new(),
            approvals: None,
            baseline: Vec::new(),
            retired: Vec::new(),
            not_applicable_rules: Vec::new(),
            settings_win: SettingsWin::Project,
        }
    }
}
