use crate::file_error_io::file_error_io;
use std::io::{self, Write};
use std::path::Path;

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
        make_parent(place, placed)?;
        if !kept_foreign(place, placed, out)? {
            let bytes = files.read_bytes(exe).map_err(|e| file_error_io(exe, &e))?;
            write_through_temp(files, place, &bytes, Some(BINARY_MODE))?;
            placed.push(RecordEntry::File(place.clone()));
            let _ = writeln!(out, "placed {}", place.display());
        }
    }
    for skill in &plan.skills {
        make_parent(skill, placed)?;
        if kept_foreign(skill, placed, out)? {
            continue;
        }
        write_through_temp(files, skill, SKILL_TEXT.as_bytes(), Some(SKILL_MODE))?;
        placed.push(RecordEntry::File(skill.clone()));
        let _ = writeln!(out, "wired skill {}", skill.display());
    }
    Ok(())
}

fn make_parent(path: &Path, placed: &mut Vec<RecordEntry>) -> io::Result<()> {
    match path.parent() {
        Some(parent) => make_dirs(parent, placed),
        None => Ok(()),
    }
}

fn kept_foreign(path: &Path, placed: &[RecordEntry], out: &mut dyn Write) -> io::Result<bool> {
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
        Ok(_) if placed.contains(&RecordEntry::File(path.to_path_buf())) => Ok(false),
        Ok(_) => {
            let _ = writeln!(
                out,
                "kept {}: it was not placed by cctao install; move it away and run cctao install again",
                path.display()
            );
            Ok(true)
        }
    }
}
