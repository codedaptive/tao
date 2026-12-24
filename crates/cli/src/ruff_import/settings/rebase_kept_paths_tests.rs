// codechi:test zut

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
    let rows = vec![
        ("0 folders up changes nothing", 0, parts(KEPT, &GLOBS), parts(KEPT, &GLOBS)),
        (
            "two globs rebase to one path",
            1,
            RuffSettingsParts {
                per_file_ignores: BTreeMap::from([
                    ("./src/a.py".into(), vec!["E7".into()]),
                    ("src/a.py".into(), vec!["E1".into()]),
                ]),
                ..RuffSettingsParts::default()
            },
            RuffSettingsParts {
                per_file_ignores: BTreeMap::from([("../src/a.py".into(), vec!["E7".into(), "E1".into()])]),
                ..RuffSettingsParts::default()
            },
        ),
        ("mixed src list", 1, parts("src = [1, \"x\"]", &[]), parts("src = [1, \"../x\"]", &[])),
        ("integer src", 1, parts("src = 1", &[]), parts("src = 1", &[])),
        (
            "1 folder up",
            1,
            parts(KEPT, &GLOBS),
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
            parts(KEPT, &GLOBS),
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
    for (name, up, input, want) in rows {
        assert_eq!(rebase_kept_paths(input, up), want, "{name}");
    }
}
