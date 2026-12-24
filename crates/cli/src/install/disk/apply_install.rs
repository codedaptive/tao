use crate::file_error_io::file_error_io;
use std::io::{self, Write};
use std::path::Path;

use super::kept_foreign::kept_foreign;
use super::make_dirs::make_dirs;
use crate::write_through_temp::write_through_temp;
use crate::{InstallPlan, RecordEntry, SKILL_TEXT};

const BINARY_MODE: u32 = 0o755;
const SKILL_MODE: u32 = 0o644;

pub(crate) fn apply_install(
    files: &dyn ports::Files,
    plan: &InstallPlan,
    exe: &Path,
    placed: &mut Vec<RecordEntry>,
    out: &mut dyn Write,
) -> io::Result<()> {
    if let Some(place) = &plan.place {
        make_parent(files, place, placed)?;
        if !kept_foreign(files, place, placed, out)? {
            let bytes = files.read_bytes(exe).map_err(|e| file_error_io(exe, &e))?;
            write_through_temp(files, place, &bytes, Some(BINARY_MODE))?;
            placed.push(RecordEntry::File(place.clone()));
            let _ = writeln!(out, "placed {}", place.display());
        }
    }
    for skill in &plan.skills {
        make_parent(files, skill, placed)?;
        if kept_foreign(files, skill, placed, out)? {
            continue;
        }
        write_through_temp(files, skill, SKILL_TEXT.as_bytes(), Some(SKILL_MODE))?;
        placed.push(RecordEntry::File(skill.clone()));
        let _ = writeln!(out, "wired skill {}", skill.display());
    }
    Ok(())
}

fn make_parent(files: &dyn ports::Files, path: &Path, placed: &mut Vec<RecordEntry>) -> io::Result<()> {
    match path.parent() {
        Some(parent) => make_dirs(files, parent, placed),
        None => Ok(()),
    }
}
