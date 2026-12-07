//! `holds_go`: whether a Go package pattern matches a Go file on disk. It reads the disk, so it has no unit-test
//! sibling: tests/narrow.rs (golangci_narrows_by_package) runs it.

use std::path::Path;

/// Whether `pattern` (`.`, `./<folder>` or `./<folder>/...`, relative to `folder`) names a folder holding a Go source
/// as `go list` reads one: a `.go` file whose name starts with neither `.` nor `_`. `./<folder>/...` looks under the
/// folder too, past the folders Go's `...` skips (a name starting with `.` or `_`, `testdata`, `vendor`) and never
/// through a link. A folder that cannot be read holds none.
pub(crate) fn holds_go(folder: &Path, pattern: &str) -> bool {
    match pattern.strip_suffix("/...") {
        Some(tree) => go_below(&folder.join(tree), true),
        None => go_below(&folder.join(pattern), false),
    }
}

/// Whether `dir` holds a Go source, looking in its folders too when `deep`.
fn go_below(dir: &Path, deep: bool) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else { return false };
    entries.flatten().any(|entry| {
        let name = entry.file_name().to_string_lossy().into_owned();
        let hidden = name.starts_with('.') || name.starts_with('_');
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => {
                deep && !hidden && name != "testdata" && name != "vendor" && go_below(&entry.path(), true)
            }
            Ok(_) => !hidden && name.ends_with(".go"),
            Err(_) => false,
        }
    })
}
