// codechi:test rit
//! Unit test for checked_files.rs: the files a run checked, from listings and rules written by hand. The rules come
//! from `RuleFile::parse` on in-memory text; nothing is read from disk.

use crate::checked_files::checked_files;
use crate::types::{NotAvailableCause, RuleRun};
use rules::{Engine, RelPath, Rule, RuleFile, RuleOutcome};
use std::path::Path;

/// The one rule of a rule file, of `engine` with `check`, carrying `scope` (TOML lines, possibly none).
fn rule(engine: &str, check: &str, scope: &str) -> Rule {
    let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"{engine}\"\ncheck = \"{check}\"\n{scope}\nfix = \"f\"\n");
    RuleFile::parse(&text, Path::new(".")).unwrap().rules.remove(0)
}

fn paths(list: &[&str]) -> Vec<RelPath> {
    list.iter().map(|path| RelPath::new(path)).collect()
}

/// A run of `rule` that ran and found nothing.
fn ran(rule: &Rule) -> RuleRun {
    RuleRun::new(rule.id.clone(), rule.engine, RuleOutcome::Findings(vec![]), Some(2))
}

#[test]
fn checked_files_cases() {
    let yaml = rule("yamllint", "truthy", "");
    let docker = rule("hadolint", "DL3008", "");
    let clippy = rule("clippy", "clippy::bool_comparison", "");
    let ruff = rule("ruff", "E711", "paths = [\"py/**\"]");
    let pylint = rule("pylint", "C0114", "paths = [\"py/**\"]");
    let vulture = rule("vulture", "unused-function", "paths = [\"py/**\"]");
    let swift = rule("swiftlint", "force_cast", "paths = [\"app/**\"]");
    let shell = rule("shellcheck", "SC2086", "paths = [\"bin/**\"]");
    let audit = rule("cargo-audit", "RUSTSEC-2020-0071", "");
    let absent = RuleRun::new(
        "r".into(),
        Engine::Ruff,
        RuleOutcome::NotAvailable { rule: "r".into(), engine: Engine::Ruff, why: "ruff not found on PATH".into() },
        None,
    )
    .with_cause(NotAvailableCause::EngineNotOnPath);
    let mixed = paths(&["ci.yml", "a.yaml", "README.md", "src/x.rs"]);
    let dockers = paths(&["api/Dockerfile.dev", "Dockerfile", "x.sh", "api/web.Dockerfile"]);
    let rust = paths(&["src/lib.rs", "README.md"]);
    let python = paths(&["py/b.py", "py/a.py", "py/data.json", "other/c.py"]);
    let engine_files = paths(&["py/d.txt", "py/pyproject.toml", "py/c.ipynb", "py/b.pyi", "py/a.py"]);
    let swifts = paths(&["app/b.swift", "app/Info.plist", "lib/c.swift"]);
    let duplicated = paths(&["py/c.py", "py/a.py", "py/c.py", "py/b.py"]);
    let scripts = paths(&["bin/deploy", "lib/x.sh"]);
    let crate_files = paths(&["src/main.rs", "Cargo.toml"]);
    // In a throwaway folder, ruff 0.17.4 `ruff check --show-files --no-cache .` reported
    // a.py, b.pyi, c.ipynb, pyproject.toml and sub/pyproject.toml.
    // pylint 4.1.4 `pylint --persistent=n --output-format=json2 --disable=all
    // --enable=unknown-option-value,useless-option-value --enable=C0114 .` reported a.py, b.pyi,
    // sub/c.py, pkg/__init__.py and pkg/d.py.
    // vulture 2.16 `vulture .` reported a.py; `vulture --help` says directories contain *.py files.
    let cases: [(&str, &Rule, RuleRun, Option<&[RelPath]>, Option<&[RelPath]>, Option<Vec<RelPath>>); 16] = [
        ("yamllint keeps the YAML", &yaml, ran(&yaml), Some(&mixed), None, Some(paths(&["a.yaml", "ci.yml"]))),
        (
            "hadolint keeps the Dockerfiles",
            &docker,
            ran(&docker),
            Some(&dockers),
            None,
            Some(paths(&["Dockerfile", "api/web.Dockerfile"])),
        ),
        ("clippy keeps the Rust sources", &clippy, ran(&clippy), Some(&rust), None, Some(paths(&["src/lib.rs"]))),
        ("ruff keeps scoped Python files, sorted", &ruff, ran(&ruff), Some(&python), None, Some(paths(&["py/a.py", "py/b.py"]))),
        (
            "ruff default file set",
            &ruff,
            ran(&ruff),
            Some(&engine_files),
            None,
            Some(paths(&["py/a.py", "py/b.pyi", "py/c.ipynb", "py/pyproject.toml"])),
        ),
        (
            "pylint default file set",
            &pylint,
            ran(&pylint),
            Some(&engine_files),
            None,
            Some(paths(&["py/a.py", "py/b.pyi"])),
        ),
        ("vulture default file set", &vulture, ran(&vulture), Some(&engine_files), None, Some(paths(&["py/a.py"]))),
        (
            "swiftlint keeps every file in scope",
            &swift,
            ran(&swift),
            Some(&swifts),
            None,
            Some(paths(&["app/Info.plist", "app/b.swift"])),
        ),
        ("no files", &ruff, ran(&ruff).with_no_files("none"), Some(&python), None, Some(vec![])),
        ("not available", &ruff, absent, Some(&python), None, Some(vec![])),
        ("no listing", &ruff, ran(&ruff), None, Some(&python), None),
        ("sorted, deduped", &ruff, ran(&ruff), Some(&duplicated), None, Some(paths(&["py/a.py", "py/b.py", "py/c.py"]))),
        ("shellcheck takes the scripts", &shell, ran(&shell), Some(&mixed), Some(&scripts), Some(paths(&["bin/deploy"]))),
        ("shellcheck with no scripts", &shell, ran(&shell), Some(&scripts), None, None),
        ("cargo-audit, its lock ignored", &audit, ran(&audit), Some(&crate_files), None, Some(paths(&["Cargo.lock"]))),
        ("cargo-audit with no listing", &audit, ran(&audit), None, None, Some(paths(&["Cargo.lock"]))),
    ];
    for (label, rule, run, files, scripts, expected) in cases {
        assert_eq!(checked_files(rule, &run, files, scripts, &[]), expected, "{label}");
    }
    // A narrowed run: the files in scope of the engine's type, cut to those an `only` entry covers; for clippy, also
    // the files of the package holding one; for ruff, instead the files under the folders it was given (a file entry
    // gives its folder, and a listed file ruff does not check gives none).
    let nested = paths(&["py/a.py", "py/sub/b.py", "py/subx/c.py", "py/d.txt", "other/e.py"]);
    let workspace = paths(&["Cargo.toml", "one/Cargo.toml", "one/README.md", "one/src/lib.rs", "one/src/other.rs", "two/Cargo.toml", "two/src/lib.rs"]);
    let cut: [(&str, &Rule, RuleRun, Option<&[RelPath]>, Option<&[RelPath]>, &[&str], Option<Vec<RelPath>>); 8] = [
        (
            "a file entry gives its folder",
            &ruff,
            ran(&ruff),
            Some(&nested),
            None,
            &["py/a.py"],
            Some(paths(&["py/a.py", "py/sub/b.py", "py/subx/c.py"])),
        ),
        ("a folder entry, not its look-alike", &ruff, ran(&ruff), Some(&nested), None, &["py/sub"], Some(paths(&["py/sub/b.py"]))),
        (
            "a file and a folder under its folder: that folder's files",
            &ruff,
            ran(&ruff),
            Some(&nested),
            None,
            &["py/a.py", "py/subx"],
            Some(paths(&["py/a.py", "py/sub/b.py", "py/subx/c.py"])),
        ),
        ("then scope", &ruff, ran(&ruff), Some(&nested), None, &["other"], Some(vec![])),
        ("a listed file of another type widens nothing", &ruff, ran(&ruff), Some(&nested), None, &["py/d.txt"], Some(vec![])),
        ("the scripts cut", &shell, ran(&shell), None, Some(&scripts), &["lib"], Some(vec![])),
        ("no listing stays unknown", &ruff, ran(&ruff), None, None, &["py"], None),
        (
            "clippy, the Rust sources of the package",
            &clippy,
            ran(&clippy),
            Some(&workspace),
            None,
            &["one/src/lib.rs"],
            Some(paths(&["one/src/lib.rs", "one/src/other.rs"])),
        ),
    ];
    for (label, rule, run, files, scripts, only, expected) in cut {
        assert_eq!(checked_files(rule, &run, files, scripts, &paths(only)), expected, "{label}");
    }
}
