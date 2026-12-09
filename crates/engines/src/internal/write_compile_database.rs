//! `write_compile_database`: a head's compile database written into the base copy with its paths moved under the
//! copy. It reads and writes the real filesystem, so it has no unit-test sibling: its proof is the zone integration
//! tests in tests/base_run.rs; the rewrites it calls have their own.

use crate::head_top_forms::head_top_forms;
use crate::rewritten_compile_commands::rewritten_compile_commands;
use crate::rewritten_compile_flags::rewritten_compile_flags;
use crate::strip_verbatim_disk::strip_verbatim_disk;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

/// The head's database `target` (read through a link, as clang-tidy would), each path under a `head_top_forms` form of
/// the head's top `top` named under the copy folder `copy`, written as a new file at `place`, its missing parent
/// folders created first. A `compile_commands.json` goes through `rewritten_compile_commands`, any other name (a
/// `compile_flags.txt`) through `rewritten_compile_flags`; relative paths are taken from `target`'s folder as it sits,
/// not where a link points, since clang takes them from the folder it found the file in. The copy's top is canonical
/// but never verbatim (`\\?\`), since clang-tidy reads it. `place` is opened with `create_new`, so an entry already
/// there (a link included) is never followed nor overwritten. Err is the why: the I/O error's or the rewrite's text.
pub(crate) fn write_compile_database(target: &Path, place: &Path, top: &Path, copy: &Path) -> Result<(), String> {
    let bytes = fs::read(target).map_err(|err| err.to_string())?;
    let heads = head_top_forms(top);
    let copy_top = strip_verbatim_disk(&fs::canonicalize(copy).map_err(|err| err.to_string())?);
    let folder = target.parent().unwrap_or(top);
    let rewritten = if target.file_name().is_some_and(|name| name == "compile_commands.json") {
        rewritten_compile_commands(&bytes, folder, &heads, &copy_top, cfg!(windows))?
    } else {
        rewritten_compile_flags(&bytes, folder, &heads, &copy_top, cfg!(windows))?
    };
    if let Some(parent) = place.parent() {
        fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(place)
        .and_then(|mut file| file.write_all(&rewritten))
        .map_err(|err| err.to_string())
}
