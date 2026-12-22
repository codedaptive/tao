// codechi:test zit
//! Tests for rebase_kept_paths.rs: the kept settings' paths and per-file globs, rebased by literal rows for 0, 1 and 2
//! folders up.

use super::rebase_kept_paths::rebase_kept_paths;
use super::ruff_settings_parts::RuffSettingsParts;
use std::collections::BTreeMap;

/// Parts with `selectors = ["E"]`, `ignore = ["E501"]`, `others` from TOML text and per-file globs each given `D100`.
fn parts(others: &str, globs: &[&str]) -> RuffSettingsParts {
    RuffSettingsParts {
        selectors: vec!["E".to_string()],
        ignore: vec!["E501".to_string()],
        per_file_ignores: globs.iter().map(|glob| (glob.to_string(), vec!["D100".to_string()])).collect::<BTreeMap<_, _>>(),
        others: others.parse().expect("literal TOML"),
    }
}

const KEPT: &str = r#"
extend = "base.toml"
cache-dir = "./.cache"
exclude = ["build/", "*.pyc", "**/gen", "/abs/x"]
src = ["src"]
line-length = 88
[lint]
exclude = ["gen/*.py", "./scripts/x.py"]
"#;
const GLOBS: [&str; 4] = ["tests/**", "./scripts/*.py", "conftest.py", "**/test_*.py"];

#[test]
fn rebase_kept_paths_rows() {
    let rows: Vec<(&str, usize, RuffSettingsParts)> = vec![
        ("0 folders up changes nothing", 0, parts(KEPT, &GLOBS)),
        (
            "1 folder up",
            1,
            parts(
                r#"
extend = "../base.toml"
cache-dir = "../.cache"
exclude = ["../build/", "*.pyc", "**/gen", "/abs/x"]
src = ["../src"]
line-length = 88
[lint]
exclude = ["../gen/*.py", "../scripts/x.py"]
"#,
                &["../tests/**", "../scripts/*.py", "conftest.py", "**/test_*.py"],
            ),
        ),
        (
            "2 folders up",
            2,
            parts(
                r#"
extend = "../../base.toml"
cache-dir = "../../.cache"
exclude = ["../../build/", "*.pyc", "**/gen", "/abs/x"]
src = ["../../src"]
line-length = 88
[lint]
exclude = ["../../gen/*.py", "../../scripts/x.py"]
"#,
                &["../../tests/**", "../../scripts/*.py", "conftest.py", "**/test_*.py"],
            ),
        ),
    ];
    for (name, up, want) in rows {
        assert_eq!(rebase_kept_paths(parts(KEPT, &GLOBS), up), want, "{name}");
    }
}
