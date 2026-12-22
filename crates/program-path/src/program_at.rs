use std::path::{Path, PathBuf};

pub fn program_at(program: &Path, cwd: Option<&Path>, current: &Path) -> PathBuf {
    match cwd {
        Some(dir) if dir.is_absolute() => dir.join(program),
        Some(dir) => current.join(dir).join(program),
        None => current.join(program),
    }
}
