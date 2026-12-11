//! `check_restore`: the refusals of a restore (SPEC-engine-settings, 3), each looked at before anything changes.
//! No sibling ZUT: it looks at the project's files on the disk (rule 11); the ZITs in
//! integration/import_restore_tests.rs and uninstall_restore_tests.rs cover it.

use super::regular_file_refusal::regular_file_refusal;
use super::restore_refusal::RestoreRefusal;
use crate::home_files::ImportRecord;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// Refused, naming the file, when: the `.old` file (`renamed` or `cut_to`) is gone; after a cut, pyproject.toml is
/// gone; in the settings file's folder a `.ruff.toml` or `ruff.toml` is there (a symbolic link included); after a cut,
/// pyproject.toml is a symbolic link or not a regular file (`regular_file_refusal`), since the tables are written back
/// in place of it; or pyproject.toml holds a `[tool.ruff]` table (a pyproject.toml that does not parse as TOML is not
/// taken to hold one). A file that is there but cannot be read is refused too, with why.
pub(crate) fn check_restore(record: &ImportRecord) -> Result<(), RestoreRefusal> {
    let settings = Path::new(&record.settings);
    let Some(old) = record.renamed.as_ref().or(record.cut_to.as_ref()).map(Path::new) else {
        return Err(refusal(
            format!("the import of {} records no .old file", record.folder),
            format!("put {} back by hand, then remove that import's line", record.settings),
        ));
    };
    if !is_there(old) {
        return Err(gone(old));
    }
    let folder = settings.parent().unwrap_or(Path::new("."));
    for name in [".ruff.toml", "ruff.toml"] {
        let file = folder.join(name);
        if is_there(&file) {
            return Err(in_the_way(format!("a ruff settings file is there: {}", file.display()), &file));
        }
    }
    let pyproject = folder.join("pyproject.toml");
    if let Some(what) = record.cut_to.as_ref().and_then(|_| regular_file_refusal(&pyproject)) {
        let fix = format!("replace {} with the file itself, then run the command again", pyproject.display());
        return Err(refusal(what, fix));
    }
    match fs::read_to_string(&pyproject) {
        Ok(text) if holds_ruff(&text) => {
            Err(in_the_way(format!("{} holds a [tool.ruff] table", pyproject.display()), &pyproject))
        }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => match record.cut_to {
            Some(_) => Err(gone(&pyproject)),
            None => Ok(()),
        },
        Err(e) => Err(refusal(
            format!("cannot read {}: {e}", pyproject.display()),
            "Fix the cause above, then run the command again.".to_string(),
        )),
    }
}

fn is_there(file: &Path) -> bool {
    fs::symlink_metadata(file).is_ok()
}

fn holds_ruff(text: &str) -> bool {
    text.parse::<toml::Table>().is_ok_and(|table| table.get("tool").and_then(|tool| tool.get("ruff")).is_some())
}

fn gone(file: &Path) -> RestoreRefusal {
    let shown = file.display();
    refusal(format!("{shown} is gone"), format!("put {shown} back, then run the command again"))
}

fn in_the_way(what: String, file: &Path) -> RestoreRefusal {
    refusal(what, format!("move {} aside (or that table out), then run the command again", file.display()))
}

fn refusal(what: String, fix: String) -> RestoreRefusal {
    RestoreRefusal { what, fix }
}
