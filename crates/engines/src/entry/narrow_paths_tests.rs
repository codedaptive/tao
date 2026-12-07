//! Unit tests for narrow_paths.rs: `only` entries written by hand under a folder that does not exist, so no entry is a
//! folder on disk; a folder entry on disk is the zone integration test's (integration/narrow_paths_tests.rs).

use super::narrow_paths;
use rules::{Engine, RelPath};
use std::path::Path;

fn paths(list: &[&str]) -> Vec<RelPath> {
    list.iter().map(|path| RelPath::new(path)).collect()
}

#[test]
fn narrow_paths_cases() {
    let cases: [(&str, Engine, &[&str], &[&str]); 4] = [
        ("ruff's files give their folder", Engine::Ruff, &["src/b.pyi", "src/a.py"], &["src"]),
        ("a file ruff does not check gives no folder", Engine::Ruff, &["src/a.py", "README.md"], &["src"]),
        ("a name that is no folder on disk and no file it checks", Engine::Ruff, &["src"], &[]),
        ("an engine that keeps every file", Engine::SwiftLint, &["Info.plist", "src"], &["Info.plist", "src"]),
    ];
    for (label, engine, only, expected) in cases {
        assert_eq!(narrow_paths(engine, Path::new("/no/such/engines-zut-folder"), &paths(only)), paths(expected), "{label}");
    }
}
