use crate::program_at;
use std::io;
use std::path::{Path, PathBuf};

pub fn separator_program(program: &Path, cwd: Option<&Path>, current: io::Result<PathBuf>) -> io::Result<PathBuf> {
    if program.is_absolute() {
        return Ok(program.to_path_buf());
    }
    match cwd {
        Some(dir) if dir.is_absolute() => Ok(program_at(program, cwd, dir)),
        _ => Ok(program_at(program, cwd, &current?)),
    }
}
