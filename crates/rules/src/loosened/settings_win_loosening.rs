//! `settings_win_loosening`: whether a change moved the rule file's `settings_win`.

use super::{Loosening, LooseningKind};
use crate::{RuleFile, SettingsWin};

/// SettingsWinChanged, `about` "settings_win", when the base's and now's `settings_win` differ, in either direction:
/// who wins over the project's own ruff settings changed, so a reviewer sees it. `before` and `after` hold the base's
/// and now's, "project" or "tao". None when they are the same.
pub(crate) fn settings_win_loosening(base: &RuleFile, now: &RuleFile) -> Option<Loosening> {
    (base.settings_win != now.settings_win).then(|| Loosening {
        kind: LooseningKind::SettingsWinChanged,
        about: "settings_win".to_string(),
        before: Some(name(base.settings_win).to_string()),
        after: Some(name(now.settings_win).to_string()),
    })
}

/// The rule-file word for `win`.
fn name(win: SettingsWin) -> &'static str {
    match win {
        SettingsWin::Project => "project",
        SettingsWin::Tao => "tao",
    }
}
