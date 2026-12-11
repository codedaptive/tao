//! `check_restore`: the refusals of a restore (SPEC-engine-settings, 3), judged from what the disk shows
//! (`RestoreFacts`) before anything changes.

use super::restore_facts::RestoreFacts;
use super::restore_refusal::RestoreRefusal;
use crate::home_files::ImportRecord;

/// Refused, naming the file, when the record names no `.old` file, or the `.old` file (`renamed` or `cut_to`) is
/// gone; then, by the import's kind:
/// - a rename: something is at the renamed settings path itself (a symbolic link included). Another ruff settings
///   file in the folder, which the import left in place, never refuses it;
/// - a cut (the settings file is pyproject.toml): pyproject.toml is gone; it is a symbolic link or not a regular file,
///   since the tables are written back in place of it; it cannot be read; or it holds a `[tool.ruff]` table (text
///   that does not parse as TOML is not taken to hold one). A `.ruff.toml` or `ruff.toml` there does not refuse it.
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
        return Ok(());
    }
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
