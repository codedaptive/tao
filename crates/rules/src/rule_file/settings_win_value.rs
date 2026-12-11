//! `settings_win_value`: the top-level `settings_win` of the rule file.

use super::problem_at::problem_at;
use super::string_value::string_value;
use crate::{Problem, SettingsWin};
use toml::de::DeTable;

/// The file's `settings_win`: Project when absent, "project" or "tao" as written. Another string is a Problem at
/// the value and a value of another type is string_value's Problem; either reads as Project.
pub(crate) fn settings_win_value(text: &str, root: &DeTable, out: &mut Vec<Problem>) -> SettingsWin {
    let Some((name, at)) = string_value(text, root, "settings_win", out) else {
        return SettingsWin::Project;
    };
    match name.as_str() {
        "project" => SettingsWin::Project,
        "tao" => SettingsWin::Tao,
        _ => {
            out.push(problem_at(text, at, format!("unknown settings_win \"{name}\""), "Use \"project\" or \"tao\"."));
            SettingsWin::Project
        }
    }
}
