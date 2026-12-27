use super::path_from_top;
use crate::Uncertain;
use ports::{ChangeKind, ChangedPath};
use rules::{Engine, Finding};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::{Path, PathBuf};

const WHY: &str = "git gave this changed file no added lines (a .gitattributes -diff, binary or diff= driver, \
                   only removed lines, or a rename or mode change alone), so this rule's findings in it were \
                   dropped as on untouched lines";

pub(crate) fn uncertain_without_added<'a>(
    findings: impl IntoIterator<Item = &'a Finding>,
    changes: &[ChangedPath],
    added: &BTreeMap<PathBuf, Vec<Range<u32>>>,
    folder: &Path,
    left_out: &[&str],
) -> Vec<Uncertain> {
    let without_added: BTreeSet<_> = changes
        .iter()
        .filter(|change| !matches!(change.kind, ChangeKind::Added | ChangeKind::Deleted))
        .map(|change| Path::new(&change.path))
        .filter(|path| added.get(*path).is_none_or(Vec::is_empty))
        .collect();
    if without_added.is_empty() {
        return Vec::new();
    }
    let mut entries = BTreeMap::new();
    for finding in findings {
        if finding.engine == Engine::Git || left_out.contains(&finding.rule.as_str()) {
            continue;
        }
        let path = finding.path.as_str();
        if without_added.contains(path_from_top(folder, path).as_path()) {
            entries.entry((path, &finding.rule)).or_insert_with(|| Uncertain {
                rule: finding.rule.clone(),
                engine: finding.engine,
                path: finding.path.clone(),
                why: WHY.into(),
            });
        }
    }
    entries.into_values().collect()
}
