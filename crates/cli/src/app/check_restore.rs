//! `check_restore`: the refusals of a restore (SPEC-engine-settings, 3), judged from what the disk shows
//! (`RestoreFacts`) before anything changes.

use super::restore_facts::RestoreFacts;
use super::restore_refusal::RestoreRefusal;
use super::ruff_settings_names::RUFF_SETTINGS_NAMES;
use crate::home_files::ImportRecord;
use rules::RuleFile;
use std::path::Path;

pub(crate) fn check_restore(record: &ImportRecord, facts: &RestoreFacts) -> Result<(), RestoreRefusal> {
    let settings = &record.settings;
    let Some(old) = record.renamed.as_ref().or(record.cut_to.as_ref()) else {
        return Err(refusal(
            format!("the import of {} records no .old file", record.folder),
            format!("put {settings} back by hand, then remove that import's line"),
        ));
    };
    if !facts.old_there {
        return Err(gone(old));
    }
    if record.renamed.is_some() {
        if facts.settings_there {
            return Err(in_the_way(format!("a ruff settings file is there: {settings}"), settings));
        }
    } else {
        check_cut(settings, facts)?;
    }
    if let Some(found) = facts.ruff_files_there.iter().find(|found| rank(found) < rank(settings)) {
        return Err(refusal(
            format!("{found} is there, and ruff reads it before {settings}"),
            format!("move {found} aside, then run the command again"),
        ));
    }
    match facts.between_files.first() {
        Some(found) => {
            let rules_folder = RuleFile::folder_of(Path::new(&record.rules)).display();
            Err(refusal(
                format!("{found} is there, between {rules_folder} and {settings}, and the search reaches it before {settings}"),
                format!("move {found} aside, then run the command again"),
            ))
        }
        None => Ok(()),
    }
}

/// The refusals of a cut, whose settings file is pyproject.toml.
fn check_cut(settings: &str, facts: &RestoreFacts) -> Result<(), RestoreRefusal> {
    if let Some(what) = &facts.pyproject_not_file {
        let fix = format!("replace {settings} with the file itself, then run the command again");
        return Err(refusal(what.clone(), fix));
    }
    match &facts.pyproject {
        Ok(Some(text)) if holds_ruff(text) => {
            Err(in_the_way(format!("{settings} holds a [tool.ruff] table"), settings))
        }
        Ok(Some(_)) => Ok(()),
        Ok(None) => Err(gone(settings)),
        Err(e) => Err(refusal(
            format!("cannot read {settings}: {e}"),
            "Fix the cause above, then run the command again.".to_string(),
        )),
    }
}

/// The place of `file`'s name in `RUFF_SETTINGS_NAMES`; a name not there comes after all of them.
fn rank(file: &str) -> usize {
    let name = Path::new(file).file_name().and_then(|name| name.to_str());
    RUFF_SETTINGS_NAMES.iter().position(|ruff| Some(*ruff) == name).unwrap_or(RUFF_SETTINGS_NAMES.len())
}

fn holds_ruff(text: &str) -> bool {
    text.parse::<toml::Table>().is_ok_and(|table| table.get("tool").and_then(|tool| tool.get("ruff")).is_some())
}

fn gone(file: &str) -> RestoreRefusal {
    refusal(format!("{file} is gone"), format!("put {file} back, then run the command again"))
}

fn in_the_way(what: String, file: &str) -> RestoreRefusal {
    refusal(what, format!("move {file} aside (or that table out), then run the command again"))
}

fn refusal(what: String, fix: String) -> RestoreRefusal {
    RestoreRefusal { what, fix }
}
