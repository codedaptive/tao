use super::file_error_why::file_error_why;
use super::find_ruff_settings::find_ruff_settings;
use super::import_plan::ImportPlan;
use super::regular_file_refusal::regular_file_refusal;
use super::ruff_config_naming::ruff_config_naming;
use super::settings_bytes_at::settings_bytes_at;
use crate::ruff_import::pyproject::cut_ruff_tables;
use crate::ruff_import::settings::{import_rule_text, plan_import_rules, rebase_kept_paths, split_ruff_settings};
use crate::UsageError;
use engines::ruff::SettingsVerdict;
use ports::Files;
use rules::RuleFile;
use std::path::{Path, PathBuf};

const TAO_RUFF: &str = "tao-ruff.toml";

pub(crate) fn plan_import(
    files: &dyn Files,
    rules: &Path,
    rule_file: &RuleFile,
    top: &Path,
    settings_verdict: &dyn Fn(&Path) -> SettingsVerdict,
) -> Result<ImportPlan, UsageError> {
    let shown = rules.display();
    let folder = RuleFile::folder_of(rules);
    let again = |file: &Path| format!("Fix {}, then import again.", file.display());
    plain(files, rules)?;
    let found = match find_ruff_settings(folder, top, &|file| settings_bytes_at(files, file))? {
        Some(found) => found,
        None => {
            return Err(refusal(
                format!("no project ruff settings inside the repository: {}", top.display()),
                "Write .ruff.toml, ruff.toml or a [tool.ruff] table in pyproject.toml between the rule file's folder \
                 and the repository top, then import again."
                    .to_string(),
            ))
        }
    };
    let settings = found.file.clone();
    plain(files, &settings)?;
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
    let parts = rebase_kept_paths(split_ruff_settings(&found.settings).map_err(not_settings)?, found.up);
    let tao_ruff = if parts.others.is_empty() {
        None
    } else {
        let text = toml::to_string(&parts.others)
            .expect("the retained TOML table has only string keys and TOML values");
        Some((folder.join(TAO_RUFF), text))
    };
    let planned = plan_import_rules(&parts, rule_file, tao_ruff.as_ref().map(|_| TAO_RUFF))
        .map_err(|e| refusal(e, again(rules)))?;
    let original = files
        .read_text(rules)
        .map_err(|e| refusal(format!("cannot read {shown}: {}", file_error_why(&e)), again(rules)))?;
    let edit = import_rule_text(&original, &planned).map_err(|e| refusal(format!("{shown}: {e}"), again(rules)))?;
    if let Some((file, _)) = &tao_ruff {
        taken(files, file)?;
    }
    let (old, cut) = if found.pyproject {
        let cut = cut_ruff_tables(&found.text)
            .map_err(not_settings)?
            .expect("the settings search found a tool.ruff table in this same pyproject.toml text");
        (settings.with_file_name("pyproject.toml.ruff.old"), Some(cut))
    } else {
        (old_name(&settings), None)
    };
    taken(files, &old)?;
    let (rules, top) = (rules.to_path_buf(), top.to_path_buf());
    Ok(ImportPlan { rules, top, original, edit, planned, settings, tao_ruff, old, cut })
}

fn old_name(file: &Path) -> PathBuf {
    let mut name = file.file_name().unwrap_or_default().to_os_string();
    name.push(".old");
    file.with_file_name(name)
}

fn taken(files: &dyn Files, file: &Path) -> Result<(), UsageError> {
    if files.read_link_info(file).is_ok() {
        return Err(refusal(
            format!("{} is already there", file.display()),
            format!("Move {} aside, then import again.", file.display()),
        ));
    }
    Ok(())
}

fn plain(files: &dyn Files, file: &Path) -> Result<(), UsageError> {
    match regular_file_refusal(files, file) {
        Some(what) => Err(refusal(what, format!("replace {} with the file itself, then import again", file.display()))),
        None => Ok(()),
    }
}

fn refusal(what: String, fix: String) -> UsageError {
    UsageError { what, fix }
}
