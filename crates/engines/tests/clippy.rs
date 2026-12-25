// codechi:test zit
#[path = "support/cargo_isolated.rs"]
mod cargo_isolated;
#[path = "support/disk_ports.rs"]
mod disk_ports;
use std::fs;

use engines::{availability_in, Availability};
use rules::{Engine, RelPath, RuleOutcome};

#[path = "support/git.rs"]
mod git_support;
#[path = "support/read_rule_file.rs"]
mod read_rule_file;

#[path = "support/run_rule.rs"]
mod run_rule;

#[test]
fn clippy_reports_only_the_requested_lint() {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-clippy", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    assert_eq!(availability_in(Engine::Clippy, &folder, disk_ports::disk_ports()), Availability::Available);
    fs::create_dir(folder.join("src")).unwrap();
    fs::write(folder.join("Cargo.toml"), "[package]\nname = \"clippy_zit\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    fs::write(folder.join("src/lib.rs"), "pub fn compare(value: bool) -> bool {\n    let unused = 1;\n    return value == true;\n}\npub fn clean(value: bool) -> bool { value }\n").unwrap();
    git_support::git(&folder, &["init", "-q"], b"");
    let outcomes = run_rule::run_rule(&folder, "clippy", "clippy::bool_comparison", "", &[], cargo_isolated::cargo_isolated(disk_ports::disk_ports(), &folder));
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(outcomes.len(), 1, "{outcomes:?}");
    let RuleOutcome::Findings(hits) = &outcomes[0] else { panic!("expected findings, got {:?}", outcomes[0]) };
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(hits[0].path, RelPath::new("src/lib.rs"));
    assert_eq!(hits[0].line, Some(3));
    assert!(hits[0].what.contains("true"), "{:?}", hits[0]);
}

#[test]
fn a_cargo_lints_allow_does_not_hide_the_check() {
    let rows = [
        ("lint-allow", "\n[lints.clippy]\nbool_comparison = \"allow\"\n", "clippy::bool_comparison", 3),
        ("group-allow", "\n[lints.clippy]\ncomplexity = { level = \"allow\", priority = -1 }\n", "clippy::bool_comparison", 3),
        ("warnings allow", "\n[lints.rust]\nwarnings = \"allow\"\n", "warnings", 2),
    ];
    let failed = std::thread::scope(|scope| {
        let cases: Vec<_> = rows.into_iter().map(|(name, lints, check, line)| {
            (name, scope.spawn(move || std::panic::catch_unwind(|| {
                let folder = std::env::temp_dir().join(format!("engines-zit-{}-clippy-{name}", std::process::id()));
                fs::create_dir(&folder).unwrap();
                let folder = fs::canonicalize(folder).unwrap();
                fs::create_dir(folder.join("src")).unwrap();
                fs::write(folder.join("Cargo.toml"), format!("[package]\nname = \"clippy_zit\"\nversion = \"0.1.0\"\nedition = \"2021\"\n{lints}")).unwrap();
                fs::write(folder.join("src/lib.rs"), "pub fn compare(value: bool) -> bool {\n    let unused = 1;\n    return value == true;\n}\npub fn clean(value: bool) -> bool { value }\n").unwrap();
                git_support::git(&folder, &["init", "-q"], b"");
                let outcomes = run_rule::run_rule(&folder, "clippy", check, "", &[], cargo_isolated::cargo_isolated(disk_ports::disk_ports(), &folder));
                fs::remove_dir_all(&folder).unwrap();
                assert_eq!(outcomes.len(), 1, "{outcomes:?}");
                let RuleOutcome::Findings(hits) = &outcomes[0] else { panic!("expected findings, got {:?}", outcomes[0]) };
                if check != "warnings" { assert_eq!(hits.len(), 1, "{name}: {hits:?}"); }
                assert!(hits.iter().any(|hit| hit.path == RelPath::new("src/lib.rs") && hit.line == Some(line)), "{name}: {hits:?}");
            })))
        }).collect();
        cases.into_iter().filter_map(|(name, handle)| {
            if handle.join().unwrap().is_err() { Some(name) } else { None }
        }).collect::<Vec<_>>()
    });
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn a_source_allow_does_not_hide_the_check() {
    let rows = [
        ("item allow", "#[allow(clippy::bool_comparison)]"),
        ("crate allow", "#![allow(clippy::bool_comparison)]"),
    ];
    let failed = std::thread::scope(|scope| {
        let cases: Vec<_> = rows.into_iter().map(|(name, attribute)| {
            (name, scope.spawn(move || std::panic::catch_unwind(|| {
                let folder = std::env::temp_dir().join(format!("engines-zit-{}-clippy-source-{name}", std::process::id()));
                fs::create_dir(&folder).unwrap();
                let folder = fs::canonicalize(folder).unwrap();
                fs::create_dir(folder.join("src")).unwrap();
                fs::write(folder.join("Cargo.toml"), "[package]\nname = \"clippy_source_zit\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
                fs::write(folder.join("src/lib.rs"), format!("{attribute}\npub fn compare(value: bool) -> bool {{\n    return value == true;\n}}\n")).unwrap();
                git_support::git(&folder, &["init", "-q"], b"");
                let outcomes = run_rule::run_rule(&folder, "clippy", "clippy::bool_comparison", "", &[], cargo_isolated::cargo_isolated(disk_ports::disk_ports(), &folder));
                fs::remove_dir_all(&folder).unwrap();
                assert_eq!(outcomes.len(), 1, "{outcomes:?}");
                let RuleOutcome::Findings(hits) = &outcomes[0] else { panic!("expected findings, got {:?}", outcomes[0]) };
                assert_eq!(hits.len(), 1, "{name}: {hits:?}");
                assert_eq!(hits[0].path, RelPath::new("src/lib.rs"), "{name}");
                assert_eq!(hits[0].line, Some(3), "{name}");
            })))
        }).collect();
        cases.into_iter().filter_map(|(name, handle)| {
            if handle.join().unwrap().is_err() { Some(name) } else { None }
        }).collect::<Vec<_>>()
    });
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn an_allow_param_naming_the_check_is_failed() {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-clippy-own-allow", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    git_support::git(&folder, &["init", "-q"], b"");
    fs::create_dir(folder.join("src")).unwrap();
    fs::write(folder.join("Cargo.toml"), "[package]\nname = \"clippy_zit\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    fs::write(folder.join("src/lib.rs"), "pub fn compare(value: bool) -> bool {\n    let unused = 1;\n    return value == true;\n}\npub fn clean(value: bool) -> bool { value }\n").unwrap();
    fs::write(folder.join("tao.toml"), "version = 1\n[[rule]]\nid = \"own-allow\"\nengine = \"clippy\"\ncheck = \"clippy::bool_comparison\"\nfix = \"Remove the comparison.\"\n[rule.params]\nallow = [\"clippy::bool-comparison\"]\n").unwrap();
    let file = read_rule_file::read_rule_file(&folder.join("tao.toml")).unwrap();
    let runs = engines::run_rules_versioned_at(&file, &folder, &[], None, cargo_isolated::cargo_isolated(disk_ports::disk_ports(), &folder)).runs;
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(runs.len(), 1, "{runs:?}");
    let RuleOutcome::Failed { stderr, .. } = &runs[0].outcome else {
        panic!("expected failure, got {:?}", runs[0].outcome);
    };
    assert_eq!(
        stderr,
        "clippy param `allow` names the rule's own check `clippy::bool_comparison` (as `clippy::bool-comparison`): cctao runs the check with --force-warn, which no allow undoes; except a finding with an exception in the rule file, which every report counts"
    );
}

#[test]
fn dashed_unknown_lint_from_real_clippy_is_not_available() {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-clippy-dashed-unknown", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    fs::create_dir(folder.join("src")).unwrap();
    fs::write(folder.join("Cargo.toml"), "[package]\nname = \"clippy_dashed_unknown_zit\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    fs::write(folder.join("src/lib.rs"), "pub fn compare(x: bool) -> bool { x == true }\n").unwrap();
    git_support::git(&folder, &["init", "-q"], b"");
    let outcomes = run_rule::run_rule(&folder, "clippy", "clippy::bool-comparisn", "", &[], cargo_isolated::cargo_isolated(disk_ports::disk_ports(), &folder));
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(outcomes.len(), 1, "{outcomes:?}");
    let RuleOutcome::NotAvailable { engine, why, .. } = &outcomes[0] else { panic!("expected NotAvailable, got {:?}", outcomes[0]) };
    assert_eq!(*engine, Engine::Clippy);
    assert!(why.starts_with("clippy "), "{why}");
    assert!(why.ends_with(" does not know the check `clippy::bool-comparisn`: it is not a lint this toolchain lists (clippy-driver -W help)"), "{why}");
}
