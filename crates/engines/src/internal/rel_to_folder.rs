use crate::folded::folded;
use program_path::strip_verbatim_disk;
use rules::RelPath;
use std::path::{Path, PathBuf};

pub(crate) fn rel_to_folder(cwd: &Path, folder: &Path, raw: &str) -> Option<RelPath> {
    let full = folded(&one_form(&cwd.join(raw)));
    let inside = full.strip_prefix(one_form(folder)).ok()?;
    Some(RelPath::from_path(inside))
}

fn one_form(path: &Path) -> PathBuf {
    if cfg!(windows) { strip_verbatim_disk(path) } else { path.into() }
}
