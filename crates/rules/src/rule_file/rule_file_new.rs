//! `RuleFile::new`: an empty rule file built in code.

use super::RuleFile;
use crate::SettingsWin;
use std::path::PathBuf;

impl RuleFile {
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
            refusal_overrides: Vec::new(),
        }
    }
}
