//! `plan_import`: the import's checks (SPEC-engine-settings, 2), each before anything is written.
//! No sibling ZUT: it reads the project's files from the disk (rule 11); the ZITs in
//! integration/import_restore_tests.rs cover it.

use super::find_ruff_settings::find_ruff_settings;
use super::import_plan::ImportPlan;
use super::regular_file_refusal::regular_file_refusal;
use super::ruff_config_naming::ruff_config_naming;
use super::settings_file_at::settings_file_at;
use crate::ruff_import::pyproject::cut_ruff_tables;
use crate::ruff_import::settings::{import_rule_text, plan_import_rules, rebase_kept_paths, split_ruff_settings};
use crate::UsageError;
use engines::ruff::SettingsVerdict;
use rules::RuleFile;
use std::fs;
use std::path::{Path, PathBuf};

/// The file the other settings go to, beside the rule file; the imported rules' `config` names it.
const TAO_RUFF: &str = "tao-ruff.toml";

/// What importing the project's ruff settings into the rule file at `rules` (read as `rule_file`) will do, `top` being
/// the repository's top. Refused, as a usage error naming the file and its fix, when: the rule file is a symbolic link
/// or not a regular file (`regular_file_refusal`); no ruff settings file is found from the rule file's folder up to
/// `top` (`find_ruff_settings`), or one found does not read; a settings name ruff reaches before the found file (an
/// earlier name in its folder, or any settings name in a folder below) is there and cannot be read, since ruff fails on
/// a file it reaches (an unreadable later name beside the found file is left in place and named as not read); the
/// settings file found is a symbolic link or not a regular file, since the import writes pyproject.toml in place and
/// renames `.ruff.toml` or `ruff.toml`; a ruff rule's `config` names that file; `settings_verdict` of that file is
/// `Rejected` (ruff rejects it) or `NotRun` (ruff could not be run, so nothing says ruff reads it); the settings or the
/// rule file's edited text do not work out; `tao-ruff.toml` is wanted and already there; the `.old` name is taken; or
/// pyproject.toml's ruff tables cannot be cut byte for byte.
pub(crate) fn plan_import(
    rules: &Path,
    rule_file: &RuleFile,
    top: &Path,
    settings_verdict: &dyn Fn(&Path) -> SettingsVerdict,
) -> Result<ImportPlan, UsageError> {
    let shown = rules.display();
    let folder = rules.parent().unwrap_or(Path::new("."));
    let again = |file: &Path| format!("Fix {}, then import again.", file.display());
    plain(rules)?;
    let found = match find_ruff_settings(folder, top, &read_from_disk) {
        Ok(Some(found)) => found,
        Ok(None) => {
            return Err(refusal(
                format!("no project ruff settings inside the repository: {}", top.display()),
                "Write .ruff.toml, ruff.toml or a [tool.ruff] table in pyproject.toml between the rule file's folder \
                 and the repository top, then import again."
                    .to_string(),
            ))
        }
        Err(e) => return Err(refusal(e, "Fix that file, then import again.".to_string())),
    };
    let settings = found.file.clone();
    plain(&settings)?;
    let (settings_shown, naming) = (settings.display(), ruff_config_naming(rule_file, &settings));
    if !naming.is_empty() {
        return Err(refusal(
            format!("the config of {} in {shown} names {settings_shown}, which the import moves", naming.join(", ")),
            format!("remove that config line from {shown}, then import again"),
        ));
    }
    match settings_verdict(&settings) {
        SettingsVerdict::Accepted => {}
        SettingsVerdict::Rejected(why) => {
            return Err(refusal(format!("ruff rejects the settings in {settings_shown}: {why}"), again(&settings)))
        }
        SettingsVerdict::NotRun(why) => {
            return Err(refusal(
                format!("ruff could not be run to judge {settings_shown}: {why}"),
                "Make ruff runnable here, then import again.".to_string(),
            ))
        }
    }
    let not_settings = |e: String| refusal(format!("{settings_shown}: {e}"), again(&settings));
    // tao-ruff.toml and the rules' globs are read from the rule file's folder, `found.up` folders below the settings.
    let parts = rebase_kept_paths(split_ruff_settings(&found.settings).map_err(not_settings)?, found.up);
    let tao_ruff = if parts.others.is_empty() {
        None
    } else {
        let text = toml::to_string(&parts.others)
            .map_err(|e| not_settings(format!("its other settings do not write as TOML: {e}")))?;
        Some((folder.join(TAO_RUFF), text))
    };
    let planned = plan_import_rules(&parts, rule_file, tao_ruff.as_ref().map(|_| TAO_RUFF))
        .map_err(|e| refusal(e, again(rules)))?;
    let original = fs::read_to_string(rules).map_err(|e| refusal(format!("cannot read {shown}: {e}"), again(rules)))?;
    let edit = import_rule_text(&original, &planned).map_err(|e| refusal(format!("{shown}: {e}"), again(rules)))?;
    if let Some((file, _)) = &tao_ruff {
        taken(file)?;
    }
    let (old, cut) = if found.pyproject {
        match cut_ruff_tables(&found.text).map_err(not_settings)? {
            Some(cut) => (settings.with_file_name("pyproject.toml.ruff.old"), Some(cut)),
            None => return Err(not_settings("it holds no [tool.ruff] table".to_string())),
        }
    } else {
        (old_name(&settings), None)
    };
    taken(&old)?;
    let (rules, top) = (rules.to_path_buf(), top.to_path_buf());
    let not_read = found.not_read;
    Ok(ImportPlan { rules, top, original, edit, planned, settings, not_read, tao_ruff, old, cut })
}

/// `file`'s bytes from the disk: Ok(None) when `settings_file_at` finds no regular file there once links are followed
/// (nothing, a folder, a symbolic link to nothing), which ruff skips; Err, in plain words, when its metadata cannot be
/// read for any other reason, or a regular file is there that cannot be read.
fn read_from_disk(file: &Path) -> Result<Option<Vec<u8>>, String> {
    match settings_file_at(file) {
        Ok(false) => Ok(None),
        Ok(true) => fs::read(file).map(Some).map_err(|e| e.to_string()),
        Err(e) => Err(e.to_string()),
    }
}

/// `file` with `.old` added to its name.
fn old_name(file: &Path) -> PathBuf {
    let mut name = file.file_name().unwrap_or_default().to_os_string();
    name.push(".old");
    file.with_file_name(name)
}

/// Refused when anything is at `file`, a dangling symbolic link included.
fn taken(file: &Path) -> Result<(), UsageError> {
    match fs::symlink_metadata(file) {
        Ok(_) => Err(refusal(
            format!("{} is already there", file.display()),
            format!("Move {} aside, then import again.", file.display()),
        )),
        Err(_) => Ok(()),
    }
}

/// Refused when `file` is a symbolic link or not a regular file (`regular_file_refusal`).
fn plain(file: &Path) -> Result<(), UsageError> {
    match regular_file_refusal(file) {
        Some(what) => Err(refusal(what, format!("replace {} with the file itself, then import again", file.display()))),
        None => Ok(()),
    }
}

fn refusal(what: String, fix: String) -> UsageError {
    UsageError { what, fix }
}
