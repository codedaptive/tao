use crate::head_top_forms::head_top_forms;
use crate::rewritten_compile_commands::rewritten_compile_commands;
use crate::rewritten_compile_flags::rewritten_compile_flags;
use crate::strip_verbatim_disk::strip_verbatim_disk;
use ports::{FileError, Files};
use std::path::Path;

pub(crate) fn write_compile_database(
    target: &Path,
    place: &Path,
    top: &Path,
    copy: &Path,
    files: &dyn Files,
) -> Result<(), String> {
    let bytes = files.read_bytes(target).map_err(|err| err.to_string())?;
    let heads = head_top_forms(top);
    let copy_top = strip_verbatim_disk(&files.resolve_dir(copy).map_err(|err| err.to_string())?);
    let folder = target.parent().unwrap_or(top);
    let rewritten = if target.file_name().is_some_and(|name| name == "compile_commands.json") {
        rewritten_compile_commands(&bytes, folder, &heads, &copy_top, cfg!(windows))?
    } else {
        rewritten_compile_flags(&bytes, folder, &heads, &copy_top, cfg!(windows))?
    };
    let parent = place.parent().ok_or_else(|| FileError::Outside.to_string())?;
    let name = place.file_name().and_then(|name| name.to_str()).ok_or_else(|| FileError::Outside.to_string())?;
    files.make_dir_all(parent).map_err(|err| err.to_string())?;
    files.write_new_file(parent, name, &rewritten).map(|_| ()).map_err(|err| err.to_string())
}
