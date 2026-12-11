//! `ruff_settings_passed`: the ruff settings files a check's ruff runs read. It reads the disk, so its test is
//! tests/ruff_settings.rs.

use super::{completed_findings, ruff_settings_file, rule_settings_file};
use crate::rule_folder::rule_folder;
use crate::types::CheckedRules;
use rules::{Engine, RuleFile};
use std::path::{Path, PathBuf};

/// The settings file S each ruff rule of `file` in `repo` ran with in the check whose runs are `checked`, in first-use
/// order and each once: the same choice the runs make (`rule_settings_file`, from the rule file's canonical folder and
/// the file `ruff_settings_file` finds for it below the repository's top). `repo` is the absolute repository top. A
/// rule adds its S only when its check run completed (`completed_findings`); a rule settled before its run (not
/// available, refused, no file to check) adds nothing, and so does a rule that runs `--isolated`. Under settings_win
/// tao a run is given a stripped copy of S in its place; S is what this names. `Err` when the rule file's folder does
/// not resolve (`cannot resolve the rule file's folder <path>: <err>`).
pub fn ruff_settings_passed(file: &RuleFile, repo: &Path, checked: &CheckedRules) -> Result<Vec<PathBuf>, String> {
    let folder = rule_folder(file, repo)
        .map_err(|err| format!("cannot resolve the rule file's folder {}: {err}", repo.join(&file.folder).display()))?;
    let top = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    let found = ruff_settings_file(&folder, &top);
    let mut passed = Vec::new();
    for rule in file.rules.iter().filter(|rule| rule.engine == Engine::Ruff) {
        if completed_findings(checked, &rule.id).is_none() {
            continue;
        }
        let Some(path) = rule_settings_file(rule, &folder, found.as_deref()) else { continue };
        if !passed.contains(&path) {
            passed.push(path);
        }
    }
    Ok(passed)
}
