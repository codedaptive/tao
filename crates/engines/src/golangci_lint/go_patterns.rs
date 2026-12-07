//! `go_patterns`: the Go package patterns golangci-lint is given for the paths a check is given.

use rules::RelPath;
use std::ffi::OsString;

/// The package patterns, in place of `./...`, for `only` (relative to the rule file's folder), in its order, each
/// pattern once: a folder (`is_dir`) gives `./<folder>/...`, every package under it; a file gives the package of the
/// folder holding it, `./<folder>`, or `.` for a file at the top. Go checks a package at a time, so a file's package
/// is linted whole. A pattern `holds_go` says matches no Go file is left out: golangci-lint fails ("no go files to
/// analyze") when no pattern it is given matches a package, where the whole run reports nothing under the path.
pub(crate) fn go_patterns(
    only: &[RelPath],
    is_dir: impl Fn(&RelPath) -> bool,
    holds_go: impl Fn(&str) -> bool,
) -> Vec<OsString> {
    let mut patterns: Vec<String> = Vec::new();
    for entry in only {
        let path = entry.as_str();
        let pattern = match path.rsplit_once('/') {
            _ if is_dir(entry) => format!("./{path}/..."),
            Some((folder, _)) => format!("./{folder}"),
            None => ".".to_string(),
        };
        if !patterns.contains(&pattern) && holds_go(&pattern) {
            patterns.push(pattern);
        }
    }
    patterns.into_iter().map(OsString::from).collect()
}
