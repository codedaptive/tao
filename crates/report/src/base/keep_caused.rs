use super::{added_since, change_rule_ids, in_folder, line_text, path_from_top, pick_caused, slash_joined};
use crate::{Oid, ReportError};
use ccvcslib::{ChangeKind, ChangedPath, GitVcs, Revision, Vcs};
use rules::{Finding, RuleFile};
use std::collections::BTreeMap;
use std::path::Path;

pub fn keep_caused(
    head: Vec<Finding>,
    base: &[Finding],
    rules: &RuleFile,
    top: &Path,
    base_commit: &Oid,
    folder: &Path,
) -> Result<Vec<Finding>, ReportError> {
    let vcs = GitVcs::default();
    let revision = Revision(base_commit.as_str().to_string());
    let (lines, changes) = added_since(&vcs, top, &revision)?;
    let renamed = renamed(changes, top, folder);
    let added = lines
        .into_iter()
        .filter_map(|(path, ranges)| Some((in_folder(folder, &path)?, ranges)))
        .collect();
    let mut head_files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut head_texts = Vec::with_capacity(head.len());
    for finding in head {
        let text = finding.line().map_or_else(Vec::new, |line| {
            let path = finding.path.as_str();
            let bytes = head_files
                .entry(path.to_string())
                .or_insert_with(|| std::fs::read(top.join(path_from_top(folder, path))).unwrap_or_default());
            line_text(bytes, line)
        });
        head_texts.push((finding, text));
    }
    let mut base_files: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
    let mut base_texts = Vec::with_capacity(base.len());
    for finding in base {
        let text = match finding.line() {
            None => Vec::new(),
            Some(line) => {
                let path = finding.path.as_str();
                if !base_files.contains_key(path) {
                    let at_top = slash_joined(&path_from_top(folder, path)).unwrap_or_default();
                    let bytes = vcs.file_bytes_at_revision(top, &revision, &at_top).map_err(ReportError::Vcs)?;
                    base_files.insert(path, bytes.unwrap_or_default());
                }
                base_files.get(path).map_or_else(Vec::new, |bytes| line_text(bytes, line))
            }
        };
        base_texts.push((finding.clone(), text));
    }
    Ok(pick_caused(head_texts, base_texts, &renamed, &added, &change_rule_ids(rules)))
}

/// Each path renamed since the base whose old path is gone from the working tree under `top`, old path to new, both
/// relative to `folder`; a rename with either path outside `folder` is left out. A copy arrives from ccvcslib as an
/// added path, not a rename; a rename whose old path is still there is left out all the same.
fn renamed(changes: Vec<ChangedPath>, top: &Path, folder: &Path) -> BTreeMap<String, String> {
    changes
        .into_iter()
        .filter_map(|change| match change.kind {
            ChangeKind::Renamed { from } if !top.join(&from).exists() => {
                Some((in_folder(folder, Path::new(&from))?, in_folder(folder, Path::new(&change.path))?))
            }
            _ => None,
        })
        .collect()
}
