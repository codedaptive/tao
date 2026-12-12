use super::go_patterns;
use crate::reads_at::ReadsAt;
use crate::HOME_VAR;
use rules::{RelPath, Rule};
use std::path::{Path, PathBuf};

pub(crate) fn golangci_lint_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    if rule.config.is_some() {
        return Vec::new();
    }
    let first = first_package(at);
    let home = (at.env)(HOME_VAR).map(|dir| at.folder.join(dir));
    std::iter::once(at.folder).chain(first.ancestors()).chain(home.as_deref())
        .flat_map(|dir| ["json", "toml", "yaml", "yml"].map(|ext| dir.join(format!(".golangci.{ext}"))))
        .find(|path| (at.read)(path).is_some())
        .into_iter().collect()
}

fn first_package(at: &ReadsAt) -> PathBuf {
    let files = || at.files.iter().map(|file| Path::new(file.as_str()));
    let is_dir = |entry: &RelPath| files().any(|file| file.starts_with(entry.as_str()) && file != Path::new(entry.as_str()));
    let holds_go = |pattern: &str| {
        let dir = pattern.trim_start_matches("./").trim_end_matches("/...");
        files().any(|file| match pattern {
            "." => file.parent() == Some(Path::new("")),
            _ if pattern.ends_with("/...") => file.starts_with(dir),
            _ => file.parent() == Some(Path::new(dir)),
        })
    };
    let patterns = go_patterns(at.given, is_dir, holds_go);
    let first = patterns.first().and_then(|s| s.to_str()).unwrap_or(".");
    at.folder.join(first.trim_start_matches("./").trim_end_matches("/..."))
}
