use std::ffi::OsStr;
use std::path::Path;

use crate::clean_env::clean_env;

pub fn cctao_path_folder(program: &str) -> Option<String> {
    let file = Path::new(program);
    if file.is_absolute() {
        return file.parent().filter(|_| executable(file)).map(|dir| dir.display().to_string());
    }
    let env = clean_env(None);
    let var = |key: &str| env.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str()).unwrap_or_default();
    let names =
        program_path::names_to_try(OsStr::new(program), program_path::pathext(Some(OsStr::new(var("PATHEXT")))));
    std::env::split_paths(var("PATH"))
        .filter(|dir| dir.is_absolute())
        .find(|dir| names.iter().any(|name| executable(&dir.join(name))))
        .map(|dir| dir.display().to_string())
}

/// A regular file with an execute bit set for anyone.
#[cfg(unix)]
fn executable(file: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    file.metadata().is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

/// A regular file: outside unix there is no execute bit to read, as procio's `is_executable`.
#[cfg(not(unix))]
fn executable(file: &Path) -> bool {
    file.is_file()
}
