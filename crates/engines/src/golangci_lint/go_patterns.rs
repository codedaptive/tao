use crate::narrow_keep::narrow_keep;
use rules::{Engine, RelPath};
use std::ffi::OsString;
use std::path::Path;

pub(crate) fn go_patterns(
    only: &[RelPath],
    is_dir: impl Fn(&RelPath) -> bool,
    holds_go: impl Fn(&str) -> bool,
) -> Vec<OsString> {
    let keep = narrow_keep(Engine::GolangciLint);
    let mut patterns: Vec<String> = Vec::new();
    for entry in only {
        let path = entry.as_str();
        let pattern = match path.rsplit_once('/') {
            _ if is_dir(entry) => format!("./{path}/..."),
            _ if !keep(Path::new(path)) => continue,
            Some((folder, _)) => format!("./{folder}"),
            None => ".".to_string(),
        };
        if !patterns.contains(&pattern) && holds_go(&pattern) {
            patterns.push(pattern);
        }
    }
    patterns.into_iter().map(OsString::from).collect()
}
