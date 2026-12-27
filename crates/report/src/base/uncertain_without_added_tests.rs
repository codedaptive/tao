// codechi:test zut
use super::uncertain_without_added;
use ports::{ChangeKind, ChangedPath};
use rules::{Engine, Finding, Kind, RelPath, Severity};
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::{Path, PathBuf};

fn finding(rule: &str, engine: Engine, path: &str, line: u32) -> Finding {
    Finding::new(rule, (engine, Kind::Quality, Severity::Error), RelPath::new(path), line, None, "w", "f")
}

fn change(path: &str, kind: ChangeKind) -> ChangedPath {
    ChangedPath { path: path.into(), kind }
}

#[test]
fn uncertain_without_added_selects_unique_sorted_changed_findings() {
    let why = "git gave this changed file no added lines (a .gitattributes -diff, binary or diff= driver, only removed lines, or a rename or mode change alone), so this rule's findings in it were dropped as on untouched lines";
    let cases: Vec<(&str, Vec<Finding>, Vec<ChangedPath>, Vec<(&str, Vec<Range<u32>>)>, &str, Vec<&str>, Vec<(&str, Engine, &str, &str)>)> = vec![
        ("changed", vec![finding("r", Engine::Clippy, "a.rs", 1)], vec![change("a.rs", ChangeKind::Changed)], vec![], "", vec![], vec![("r", Engine::Clippy, "a.rs", why)]),
        ("rules and paths sorted", vec![finding("z", Engine::Clippy, "b.rs", 1), finding("z", Engine::Clippy, "a.rs", 1), finding("a", Engine::Ruff, "a.rs", 2)], vec![change("a.rs", ChangeKind::Changed), change("b.rs", ChangeKind::Changed)], vec![], ".", vec![], vec![("a", Engine::Ruff, "a.rs", why), ("z", Engine::Clippy, "a.rs", why), ("z", Engine::Clippy, "b.rs", why)]),
        ("added range", vec![finding("r", Engine::Clippy, "a.rs", 1)], vec![change("a.rs", ChangeKind::Changed)], vec![("a.rs", vec![1..2])], "", vec![], vec![]),
        ("empty ranges", vec![finding("r", Engine::Clippy, "a.rs", 1)], vec![change("a.rs", ChangeKind::Changed)], vec![("a.rs", vec![])], "", vec![], vec![("r", Engine::Clippy, "a.rs", why)]),
        ("rename", vec![finding("r", Engine::Clippy, "a.rs", 1)], vec![change("a.rs", ChangeKind::Renamed { from: "old.rs".into() })], vec![], "", vec![], vec![("r", Engine::Clippy, "a.rs", why)]),
        ("added file", vec![finding("r", Engine::Clippy, "a.rs", 1)], vec![change("a.rs", ChangeKind::Added)], vec![], "", vec![], vec![]),
        ("deleted file", vec![finding("r", Engine::Clippy, "a.rs", 1)], vec![change("a.rs", ChangeKind::Deleted)], vec![], "", vec![], vec![]),
        ("untracked", vec![finding("r", Engine::Clippy, "a.rs", 1)], vec![], vec![], "", vec![], vec![]),
        ("git", vec![finding("r", Engine::Git, "a.rs", 1)], vec![change("a.rs", ChangeKind::Changed)], vec![], "", vec![], vec![]),
        ("duplicate rule", vec![finding("r", Engine::Clippy, "a.rs", 1), finding("r", Engine::Clippy, "a.rs", 2)], vec![change("a.rs", ChangeKind::Changed)], vec![], "", vec![], vec![("r", Engine::Clippy, "a.rs", why)]),
        ("watch", vec![finding("watch", Engine::Clippy, "a.rs", 1)], vec![change("a.rs", ChangeKind::Changed)], vec![], "", vec!["watch"], vec![]),
        ("out of play", vec![finding("out", Engine::Clippy, "a.rs", 1)], vec![change("a.rs", ChangeKind::Changed)], vec![], "", vec!["out"], vec![]),
        ("subfolder", vec![finding("r", Engine::Clippy, "a.rs", 1)], vec![change("sub/a.rs", ChangeKind::Changed)], vec![], "sub", vec![], vec![("r", Engine::Clippy, "a.rs", why)]),
    ];
    let mut failures = Vec::new();
    for (name, findings, changes, ranges, folder, left_out, expected) in cases {
        let added: BTreeMap<PathBuf, Vec<Range<u32>>> = ranges.into_iter().map(|(p, r)| (PathBuf::from(p), r)).collect();
        let actual = uncertain_without_added(&findings, &changes, &added, Path::new(folder), &left_out);
        let fields: Vec<_> = actual.iter().map(|e| (e.rule.as_str(), e.engine, e.path.as_str(), e.why.as_str())).collect();
        if fields != expected {
            failures.push(format!("{name}: expected {expected:?}, got {fields:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
