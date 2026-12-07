//! `cctao_path_folder`: the folder that gives `cctao` a program on the PATH it gets in acceptance (`clean_env`). It
//! looks at files only, as `cctao`'s own lookup does (procio's `which`: in each absolute PATH folder the names
//! `names_to_try` gives, under PATHEXT on Windows; an executable regular file on unix, any regular file elsewhere),
//! and runs nothing.

use std::path::Path;

use crate::clean_env::clean_env;

/// The extensions used when PATHEXT lists none: a copy of `DEFAULT_PATHEXT` in `crates/procio/src/names_to_try.rs`,
/// since procio keeps `names_to_try` private.
const DEFAULT_PATHEXT: [&str; 4] = [".COM", ".EXE", ".BAT", ".CMD"];

/// The first absolute folder on the PATH `clean_env(None)` gives `cctao` that holds an executable file (`executable`)
/// under one of `program`'s names (`names`), each folder trying the names in order; None when no folder does. A
/// `program` given as an absolute path is that file, wherever the PATH points: its parent folder when it is an
/// executable file, else None.
pub fn cctao_path_folder(program: &str) -> Option<String> {
    let file = Path::new(program);
    if file.is_absolute() {
        return file.parent().filter(|_| executable(file)).map(|dir| dir.display().to_string());
    }
    let env = clean_env(None);
    let var = |key: &str| env.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str()).unwrap_or_default();
    // cctao applies PATHEXT on Windows only, and reads its own process's, which is clean_env's vars.
    let names = if cfg!(windows) { pathext_names(program, var("PATHEXT")) } else { vec![program.to_string()] };
    std::env::split_paths(var("PATH"))
        .filter(|dir| dir.is_absolute())
        .find(|dir| names.iter().any(|name| executable(&dir.join(name))))
        .map(|dir| dir.display().to_string())
}

/// The file names to try for `program` under the PATHEXT value `pathext`, in order: a copy of `names_to_try` in
/// `crates/procio/src/names_to_try.rs`, since procio keeps it private. None for a name holding `:`; the name as given
/// when it already ends (ASCII case-insensitive) in a listed extension; else the name with each listed extension
/// appended. A listed extension is an item that starts with `.` and has more to it; a value with none uses
/// `DEFAULT_PATHEXT`.
fn pathext_names(program: &str, pathext: &str) -> Vec<String> {
    if program.contains(':') {
        return Vec::new();
    }
    let listed: Vec<&str> = pathext.split(';').filter(|item| item.len() > 1 && item.starts_with('.')).collect();
    let extensions = if listed.is_empty() { DEFAULT_PATHEXT.to_vec() } else { listed };
    let has_listed = |ext: &&str| {
        program.len().checked_sub(ext.len()).is_some_and(|start| {
            program.as_bytes()[start..].eq_ignore_ascii_case(ext.as_bytes())
        })
    };
    if extensions.iter().any(has_listed) {
        return vec![program.to_string()];
    }
    extensions.iter().map(|ext| format!("{program}{ext}")).collect()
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
