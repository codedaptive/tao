// codechi:test zut
use super::absent_skipped::absent_skipped;
use crate::Skipped;
use ports::WorkTreeState::*;
use rules::{Engine, RelPath, RuleFile};
use std::path::Path;

#[test]
fn absent_skipped_cases() {
    let text = "version = 1\n[[rule]]\nid = \"r\"\nengine = \"ruff\"\ncheck = \"E711\"\nfix = \"f\"\npaths = [\"src/**\"]\n";
    let file = RuleFile::parse(text, Path::new(".")).unwrap();
    let left = Skipped {
        rule: "r".into(), engine: Engine::Ruff, path: RelPath::new("src/z.py"),
        why: "git marks it skip-worktree; no engine was given it".into(),
    };
    let missing = Skipped {
        rule: "r".into(), engine: Engine::Ruff, path: RelPath::new("src/a.py"),
        why: "tracked but not in the working tree; no engine was given it".into(),
    };
    let z = (RelPath::new("src/z.py"), LeftOut);
    let a = (RelPath::new("src/a.py"), Missing);
    for (name, paths, only, keep, expected) in [
        ("left out", vec![z.clone()], Some("src"), true, vec![left.clone()]),
        ("missing", vec![a.clone()], Some("src/a.py"), true, vec![missing.clone()]),
        ("checked out", vec![(RelPath::new("src/a.py"), CheckedOut)], Some("src"), true, vec![]),
        ("outside only", vec![z.clone()], Some("src/a.py"), true, vec![]),
        ("outside paths", vec![(RelPath::new("lib/a.py"), Missing)], Some("lib"), true, vec![]),
        ("rejected", vec![a.clone()], Some("src"), false, vec![]),
        ("whole run", vec![z.clone()], None, true, vec![]),
        ("index order", vec![z, a], Some("src"), true, vec![left, missing]),
    ] {
        let only = only.map(RelPath::new);
        assert_eq!(absent_skipped(&file.rules[0], &paths, only.as_slice(), &|_| keep), expected, "{name}");
    }
}
