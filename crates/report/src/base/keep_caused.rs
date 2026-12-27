use super::{
    added_since, as_head_path, change_rule_ids, in_folder, is_change, line_text, path_from_top, pick_caused, slash_joined,
};
use crate::{Oid, ReportError, ReportPorts};
use ports::{ChangeKind, ChangedPath, FileError, Files};
use rules::{Finding, RuleFile};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub fn keep_caused(
    head: Vec<Finding>,
    base: &[Finding],
    rules: &RuleFile,
    top: &Path,
    base_commit: &Oid,
    folder: &Path,
    ports: &ReportPorts,
) -> Result<Vec<Finding>, ReportError> {
    let revision = ports::Oid(base_commit.as_str().to_string());
    let (lines, changes) = added_since(ports.repo, top, &revision)?;
    let renamed = renamed(&changes, top, folder, ports.files);
    let added = lines
        .into_iter()
        .filter_map(|(path, ranges)| Some((in_folder(folder, &path)?, ranges)))
        .collect();
    let change_rules = change_rule_ids(rules);
    let head_pairs: BTreeSet<_> = head
        .iter()
        .filter(|finding| !is_change(finding, &change_rules))
        .map(|finding| (finding.rule.clone(), finding.path.as_str().to_owned()))
        .collect();
    let read_head = |path: &str| {
        match ports.files.read_no_follow(top, &top.join(path_from_top(folder, path))) {
            Ok(bytes) => (bytes, false),
            Err(error) => (Vec::new(), error == FileError::Link),
        }
    };
    let mut head_files = BTreeMap::new();
    let mut head_texts = Vec::with_capacity(head.len());
    for finding in head {
        let text = finding.line().map_or_else(Vec::new, |line| {
            let path = finding.path.as_str();
            let (bytes, _) = head_files.entry(path.to_string()).or_insert_with(|| read_head(path));
            line_text(bytes, line)
        });
        head_texts.push((finding, text));
    }
    let mut read_base = |path: &str| -> Result<Vec<u8>, ReportError> {
        let at_top = slash_joined(&path_from_top(folder, path));
        if !at_top.as_deref().is_some_and(|name| under_change(name, &changes)) {
            let (bytes, linked) = head_files.remove(path).unwrap_or_else(|| read_head(path));
            if !linked {
                return Ok(bytes);
            }
        }
        let Some(at_top) = at_top else { return Ok(Vec::new()) };
        Ok(ports.repo.read_no_follow_at_revision(top, &revision, &at_top)
            .map_err(ReportError::Vcs)?
            .unwrap_or_default())
    };
    let mut base_files: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
    let mut base_texts = Vec::with_capacity(base.len());
    for finding in base {
        let path = finding.path.as_str();
        let text = match finding.line().filter(|_| {
            !is_change(finding, &change_rules)
                && head_pairs.contains(&(finding.rule.clone(), as_head_path(&renamed, path).to_owned()))
        }) {
            None => Vec::new(),
            Some(line) => {
                if !base_files.contains_key(path) {
                    base_files.insert(path, read_base(path)?);
                }
                base_files.get(path).map_or_else(Vec::new, |bytes| line_text(bytes, line))
            }
        };
        base_texts.push((finding.clone(), text));
    }
    Ok(pick_caused(head_texts, base_texts, &renamed, &added, &change_rules))
}

fn under_change(at_top: &str, changes: &[ChangedPath]) -> bool {
    let covers = |path: &str| {
        at_top == path || at_top.strip_prefix(path).is_some_and(|rest| rest.starts_with('/'))
    };
    changes.iter().any(|change| {
        covers(&change.path) || matches!(&change.kind, ChangeKind::Renamed { from } if covers(from))
    })
}

fn renamed(changes: &[ChangedPath], top: &Path, folder: &Path, files: &dyn Files) -> BTreeMap<String, String> {
    changes
        .iter()
        .filter_map(|change| match &change.kind {
            ChangeKind::Renamed { from }
                if matches!(files.read_no_follow(top, &top.join(from)), Err(FileError::NotFound)) =>
            {
                Some((in_folder(folder, Path::new(from))?, in_folder(folder, Path::new(&change.path))?))
            }
            _ => None,
        })
        .collect()
}
