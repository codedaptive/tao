// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
use std::fs;
use std::path::Path;

use engines::{availability_in, run_rules_versioned_at, Availability};
use rules::{Engine, RelPath, RuleOutcome};

#[path = "support/read_rule_file.rs"]
mod read_rule_file;
#[path = "support/git.rs"]
mod git_support;

#[path = "support/run_rule.rs"]
mod run_rule;

#[test]
#[cfg_attr(windows, ignore = "SwiftLint publishes no Windows build")]
fn swiftlint_reports_force_cast_but_not_other_rules_or_clean_lines() {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-swiftlint", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    assert_eq!(availability_in(Engine::SwiftLint, &folder, disk_ports::disk_ports()), Availability::Available);
    fs::write(folder.join("Example.swift"), "func example(_ value: Any) {  \n    let text = value as! String\n    print(text)\n}\n").unwrap();
    git_support::git(&folder, &["init", "-q"], b"");
    let outcomes = run_rule::run_rule(&folder, "swiftlint", "force_cast", "", &[], disk_ports::disk_ports());
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(outcomes.len(), 1, "{outcomes:?}");
    let RuleOutcome::Findings(hits) = &outcomes[0] else { panic!("expected findings, got {:?}", outcomes[0]) };
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(hits[0].path, RelPath::new("Example.swift"));
    assert_eq!(hits[0].line, Some(2));
    assert!(hits[0].what.to_lowercase().contains("cast"), "{:?}", hits[0]);
}

#[cfg(unix)]
#[test]
fn swiftlint_finding_in_a_private_tmp_repo_is_kept() {
    let folder = Path::new("/tmp").join(format!("engines-zit-{}-swiftlint-private", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    assert_eq!(availability_in(Engine::SwiftLint, &folder, disk_ports::disk_ports()), Availability::Available);
    fs::create_dir(folder.join("Sources")).unwrap();
    fs::write(folder.join("Sources/Cast.swift"), "func example(_ value: Any) {\n    let text = value as! String\n    print(text)\n}\n").unwrap();
    git_support::git(&folder, &["init", "-q"], b"");
    let outcomes = run_rule::run_rule(&folder, "swiftlint", "force_cast", "", &[], disk_ports::disk_ports());
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(outcomes.len(), 1, "{outcomes:?}");
    #[cfg(target_os = "macos")]
    assert!(folder.starts_with("/private/tmp"), "{folder:?}");
    let RuleOutcome::Findings(hits) = &outcomes[0] else { panic!("expected findings, got {:?}", outcomes[0]) };
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(hits[0].path, RelPath::new("Sources/Cast.swift"));
    assert_eq!(hits[0].line, Some(2));
}

#[cfg(unix)]
#[test]
fn swiftlint_finding_in_a_repository_reached_through_a_link_is_placed() {
    let rows = [("own symlink", true), ("tmp", false)];
    let failed = std::thread::scope(|scope| {
        let cases: Vec<_> = rows.into_iter().map(|(name, own_link)| {
            (name, scope.spawn(move || std::panic::catch_unwind(|| {
                let base = if own_link { std::env::temp_dir() } else { Path::new("/tmp").to_path_buf() };
                let folder = base.join(format!("engines-zit-{}-swiftlint-linked-{name}", std::process::id()));
                fs::create_dir(&folder).unwrap();
                let link = base.join(format!("engines-zit-{}-swiftlint-link-{name}", std::process::id()));
                let repo = if own_link {
                    std::os::unix::fs::symlink(&folder, &link).unwrap();
                    &link
                } else {
                    &folder
                };
                git_support::git(&folder, &["init", "-q"], b"");
                fs::create_dir(folder.join("Sources")).unwrap();
                fs::write(folder.join("Sources/Cast.swift"), "func example(_ value: Any) {\n    let text = value as! String\n    print(text)\n}\n").unwrap();
                fs::write(folder.join("tao.toml"), "version = 1\n[[rule]]\nid = \"no-force-cast\"\nengine = \"swiftlint\"\ncheck = \"force_cast\"\nfix = \"Avoid force casts.\"\npaths = [\"Sources/**\"]\n").unwrap();
                let file = read_rule_file::read_rule_file(&repo.join("tao.toml")).unwrap();
                let runs = run_rules_versioned_at(&file, repo, &[], None, disk_ports::disk_ports()).runs;
                if own_link { fs::remove_file(&link).unwrap(); }
                fs::remove_dir_all(&folder).unwrap();
                assert_eq!(runs.len(), 1, "{name}: {runs:?}");
                let RuleOutcome::Findings(findings) = &runs[0].outcome else {
                    panic!("{name}: expected findings, got {:?}", runs[0].outcome);
                };
                assert_eq!(findings.len(), 1, "{name}: {findings:?}");
                assert_eq!(findings[0].path, RelPath::new("Sources/Cast.swift"), "{name}");
                assert_eq!(findings[0].line(), Some(2), "{name}");
            })))
        }).collect();
        cases.into_iter().filter_map(|(name, handle)| {
            if handle.join().unwrap().is_err() { Some(name) } else { None }
        }).collect::<Vec<_>>()
    });
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
#[cfg_attr(windows, ignore = "SwiftLint publishes no Windows build")]
fn swiftlint_unknown_rule_is_not_available_naming_the_identifier() {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-swiftlint-unknown", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    git_support::git(&folder, &["init", "-q"], b"");
    assert_eq!(availability_in(Engine::SwiftLint, &folder, disk_ports::disk_ports()), Availability::Available);
    fs::write(folder.join("Example.swift"), "let value = 1\n").unwrap();
    fs::write(folder.join("tao.toml"), "version = 1\n[[rule]]\nid = \"unknown-swift-rule\"\nengine = \"swiftlint\"\ncheck = \"no_such_rule\"\nfix = \"Name a known rule.\"\n").unwrap();
    let file = read_rule_file::read_rule_file(&folder.join("tao.toml")).unwrap();
    let version_output = procio::run(&procio::Cmd {
        args: vec!["version".into()], cwd: Some(folder.clone()), ..procio::Cmd::new("swiftlint")
    }, &host::SystemClock::default()).unwrap();
    let outcomes = run_rules_versioned_at(&file, &folder, &[], None, disk_ports::disk_ports()).runs.into_iter().map(|run| (run.rule, run.outcome)).collect::<Vec<_>>();
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(outcomes.len(), 1, "{outcomes:?}");
    assert_eq!(outcomes[0].0, "unknown-swift-rule");
    let RuleOutcome::NotAvailable { rule, engine, why } = &outcomes[0].1 else {
        panic!("expected NotAvailable, got {:?}", outcomes[0].1);
    };
    assert_eq!((rule.as_str(), *engine), ("unknown-swift-rule", Engine::SwiftLint));
    assert_eq!(version_output.code, Some(0));
    let stdout = String::from_utf8(version_output.stdout).unwrap();
    let version = stdout.lines().next().unwrap().split_whitespace().next().unwrap();
    assert!(why.starts_with(&format!("swiftlint {version} does not know the check `no_such_rule`: ")), "{why}");
    assert!(
        why.ends_with(" does not know the check `no_such_rule`: warning: 'no_such_rule' is not a valid rule identifier"),
        "{why}"
    );
}

#[test]
#[cfg_attr(windows, ignore = "SwiftLint publishes no Windows build")]
fn swiftlint_config_silencers_are_turned_off() {
    let cast_source = "func example(_ value: Any) {\n    let text = value as! String\n    print(text)\n}\n";
    let complex_source = "func f(_ a: Int) -> Int {\n    if a == 1 { return 1 }\n    if a == 2 { return 2 }\n    if a == 3 { return 3 }\n    if a == 4 { return 4 }\n    return 0\n}\n";
    let cast_rule = "check = \"force_cast\"\nfix = \"Avoid force casts.\"\n";
    let rows = [
        ("excluded", ".swiftlint.yml", "excluded:\n  - Legacy\n", "Example.swift", "Legacy/Cast.swift", false, cast_rule, cast_source, Some(2), false),
        ("included", ".swiftlint.yml", "included:\n  - Sources\n", "Sources/Clean.swift", "Other/Cast.swift", false, cast_rule, cast_source, Some(2), false),
        ("disabled_rules", ".swiftlint.yml", "disabled_rules:\n  - force_cast\n", "", "Example.swift", false, cast_rule, cast_source, Some(2), false),
        ("nested only_rules", "Sub/.swiftlint.yml", "only_rules:\n  - todo\n", "Example.swift", "Sub/Cast.swift", false, cast_rule, cast_source, Some(2), false),
        ("nested disabled_rules", "Sub/.swiftlint.yml", "disabled_rules:\n  - force_cast\n", "Example.swift", "Sub/Cast.swift", true, cast_rule, cast_source, Some(2), false),
        ("root only_rules", ".swiftlint.yml", "only_rules:\n  - todo\n", "", "Example.swift", false, cast_rule, cast_source, Some(2), false),
        ("explicit config nested disabled_rules", "Sub/.swiftlint.yml", "disabled_rules:\n  - force_cast\n", "", "Sub/Cast.swift", false, "check = \"force_cast\"\nfix = \"Avoid force casts.\"\nconfig = \"lint.yml\"\n", cast_source, Some(2), true),
        ("threshold run nested disabled_rules", "Sub/.swiftlint.yml", "disabled_rules:\n  - cyclomatic_complexity\n", "", "Sub/Complex.swift", false, "check = \"cyclomatic_complexity\"\nfix = \"Reduce complexity.\"\n[rule.params]\nmax_complexity = 1\n", complex_source, None, false),
    ];
    let failed = std::thread::scope(|scope| {
        let cases: Vec<_> = rows.into_iter().map(|(name, config_path, config, clean, cast, expect_failed, rule, source, line, explicit_config)| {
            (name, scope.spawn(move || std::panic::catch_unwind(|| {
                let folder = std::env::temp_dir().join(format!("engines-zit-{}-swiftlint-{name}", std::process::id()));
                fs::create_dir(&folder).unwrap();
                let folder = fs::canonicalize(folder).unwrap();
                git_support::git(&folder, &["init", "-q"], b"");
                fs::write(folder.join("tao.toml"), format!("version = 1\n[[rule]]\nid = \"swiftlint-check\"\nengine = \"swiftlint\"\n{rule}")).unwrap();
                if explicit_config { fs::write(folder.join("lint.yml"), "opt_in_rules: []\n").unwrap(); }
                for path in [config_path, cast].into_iter().chain((!clean.is_empty()).then_some(clean)) {
                    fs::create_dir_all(folder.join(path).parent().unwrap()).unwrap();
                }
                fs::write(folder.join(config_path), config).unwrap();
                if !clean.is_empty() { fs::write(folder.join(clean), "let value = 1\n").unwrap(); }
                fs::write(folder.join(cast), source).unwrap();
                let file = read_rule_file::read_rule_file(&folder.join("tao.toml")).unwrap();
                let runs = run_rules_versioned_at(&file, &folder, &[], None, disk_ports::disk_ports()).runs;
                fs::remove_dir_all(&folder).unwrap();
                assert_eq!(runs.len(), 1, "{name}: {runs:?}");
                if expect_failed {
                    let RuleOutcome::Failed { stderr, .. } = &runs[0].outcome else {
                        panic!("{name}: expected failure, got {:?}", runs[0].outcome);
                    };
                    assert_eq!(stderr, &format!("{}: line 2: `disabled_rules` turns off `force_cast`, and swiftlint applies a nested config's `disabled_rules` even under --only-rule; exceptions go in the rule file", Path::new("Sub").join(".swiftlint.yml").display()), "{name}");
                } else {
                    let RuleOutcome::Findings(findings) = &runs[0].outcome else {
                        panic!("{name}: expected findings, got {:?}", runs[0].outcome);
                    };
                    assert_eq!(findings.len(), 1, "{name}: {findings:?}");
                    assert_eq!(findings[0].path, RelPath::new(cast), "{name}");
                    if let Some(line) = line { assert_eq!(findings[0].line(), Some(line), "{name}"); }
                }
            })))
        }).collect();
        cases.into_iter().filter_map(|(name, handle)| {
            if handle.join().unwrap().is_err() { Some(name) } else { None }
        }).collect::<Vec<_>>()
    });
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
#[cfg_attr(windows, ignore = "SwiftLint publishes no Windows build")]
fn d1_swiftlint_comma_separated_identifier_is_an_error() {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-swiftlint-invalid", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    assert_eq!(availability_in(Engine::SwiftLint, &folder, disk_ports::disk_ports()), Availability::Available);
    fs::write(folder.join("Example.swift"), "let value = 1\n").unwrap();
    git_support::git(&folder, &["init", "-q"], b"");
    let outcomes = run_rule::run_rule(&folder, "swiftlint", "force_cast,force_try", "", &[], disk_ports::disk_ports());
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(outcomes.len(), 1, "{outcomes:?}");
    let RuleOutcome::NotAvailable { rule, engine, why } = &outcomes[0] else { panic!("expected NotAvailable, got {:?}", outcomes[0]) };
    assert_eq!((rule.as_str(), *engine), ("test-rule", Engine::SwiftLint));
    assert!(why.ends_with("does not know the check `force_cast,force_try`: warning: 'force_cast,force_try' is not a valid rule identifier"), "{why}");
}
