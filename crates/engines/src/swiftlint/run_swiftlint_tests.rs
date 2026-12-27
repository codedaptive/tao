// codechi:test zut
use super::SWIFTLINT;
use crate::check_host::check_host;
use crate::entry::{Entry, Pick};
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::host::Host;
use crate::EnginePorts;
use ports::{Cmd, FileError, Output};
use ports_fakes::{FakeFiles, FilesOp};
use rules::{Engine, RelPath, Rule, Scope};
use std::cell::RefCell;
use std::ffi::OsString;
use std::path::Path;

#[test]
fn run_swiftlint_fails_before_launch_without_a_working_copy() {
    let rule = Rule::new("casts", Engine::SwiftLint, "force_cast");
    let got = check_host(fake_ports(), None, |host| {
        let host = Host { run: &|cmd| panic!("unexpected command: {cmd:?}"), ..*host };
        (SWIFTLINT.run)(&SWIFTLINT, &rule, Path::new(FAKE_TOP), &host)
    });
    assert_eq!(got, Err(crate::types::Stop::Failed { code: None, stderr: "not a working copy".into() }));
}

#[test]
fn run_swiftlint_fails_before_launch_when_the_check_command_is_too_long() {
    let folder = Path::new(FAKE_TOP);
    let long = "a".repeat(200);
    let paths: Vec<String> = (0..200).map(|n| format!("{long}{n}.swift")).collect();
    let repo = fake_copy(&paths.iter().map(String::as_str).collect::<Vec<_>>());
    let files = paths.iter().fold(FakeFiles::new(), |files, path| files.with_file(folder.join(path), ""));
    let rule = Rule::new("casts", Engine::SwiftLint, "force_cast");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    let got = check_host(ports, None, |host| {
        let host = Host { run: &|cmd| panic!("unexpected command: {:?}", cmd.program), ..*host };
        (SWIFTLINT.run)(&SWIFTLINT, &rule, folder, &host)
    });
    let stderr = "swiftlint: could not run: the command line exceeds the 32,767-character limit".into();
    assert_eq!(got, Err(crate::types::Stop::Failed { code: None, stderr }));
}

#[test]
fn run_swiftlint_stops_before_launch_when_the_rule_covers_no_swift_file() {
    let folder = Path::new(FAKE_TOP);
    for (name, path) in [("outside scope", "Other.swift"), ("not Swift", "Src/A.py")] {
        let repo = fake_copy(&[path]);
        let files = FakeFiles::new().with_folder(folder.join("Src")).with_file(folder.join(path), "");
        let mut rule = Rule::new("casts", Engine::SwiftLint, "force_cast");
        rule.paths = vec!["Src/*".into()];
        rule.scope = Scope::build(&rule.paths, &[], None).unwrap();
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        let got = check_host(ports, None, |host| {
            let host = Host { run: &|cmd| panic!("{name}: unexpected command: {cmd:?}"), ..*host };
            (SWIFTLINT.run)(&SWIFTLINT, &rule, folder, &host)
        });
        assert_eq!(got, Err(crate::types::Stop::NoFiles { why: "no file its engine checks".into() }), "{name}");
    }
}

#[test]
fn run_swiftlint_refuses_an_unreadable_own_config_before_launch() {
    let folder = Path::new(FAKE_TOP);
    let repo = fake_copy(&["Src/A.swift"]);
    let mut failed = Vec::new();
    for (name, bytes, error, threshold, explicit) in [
        ("read error", &b""[..], "permission denied", false, false),
        ("not UTF-8", &[0xff, 0xfe, b'x'][..], "not UTF-8 text", false, false),
        ("not UTF-8 with threshold", &[0xff, 0xfe, b'x'][..], "not UTF-8 text", true, false),
        ("explicit config skips own", &[0xff, 0xfe, b'x'][..], "", false, true),
    ] {
        let mut files = FakeFiles::new()
            .with_file(folder.join("Src/A.swift"), "")
            .with_file(folder.join(".swiftlint.yml"), bytes)
            .with_file(folder.join("lint.yml"), "");
        if name == "read error" {
            files = files.with_failing_call(FilesOp::ReadText, 1, FileError::Other(error.into()))
                .with_failing_call(FilesOp::ReadBytes, 1, FileError::Other(error.into()));
        }
        let mut rule = Rule::new("r", Engine::SwiftLint, if threshold { "cyclomatic_complexity" } else { "force_cast" });
        if threshold { rule.params.insert("max_complexity".into(), 7.into()); }
        if explicit { rule.config = Some("lint.yml".into()); }
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        let runs = std::cell::Cell::new(0);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            check_host(ports, None, |host| {
                let run = |cmd: &Cmd| {
                    assert!(explicit, "unexpected command: {cmd:?}");
                    runs.set(runs.get() + 1);
                    Ok(Output { code: Some(0), stdout: b"[]".to_vec(), stderr: Vec::new() })
                };
                (SWIFTLINT.run)(&SWIFTLINT, &rule, folder, &Host { run: &run, ..*host })
            })
        }));
        let expected = if explicit {
            Ok(Vec::new())
        } else {
            Err(crate::types::Stop::Failed {
                code: None, stderr: format!(".swiftlint.yml: cctao cannot read it: {error}; exceptions go in the rule file"),
            })
        };
        if !matches!(result, Ok(ref got) if *got == expected) || runs.get() != usize::from(explicit) {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn run_swiftlint_carries_nested_uncertainty() {
    use crate::types::Uncertain;
    use std::cell::Cell;

    let folder = Path::new(FAKE_TOP);
    for (name, explicit, params, listed, only, expected) in [
        ("plain", false, false, vec!["Sources/App/x.swift"], vec![], true),
        ("config", true, false, vec!["Sources/App/x.swift"], vec![], false),
        ("params", false, true, vec!["Sources/App/x.swift"], vec![], false),
        ("refusal", false, false, vec!["Sources/App/x.swift"], vec![], false),
        ("only deep file", false, false, vec!["Sources/App/x.swift", "Sources/App/Deep/y.swift"], vec!["Sources/App/Deep/y.swift"], true),
        ("only direct file", false, false, vec!["Sources/App/x.swift", "Sources/App/Deep/y.swift"], vec!["Sources/App/x.swift"], true),
        ("only parent directory", false, false, vec!["Sources/App/x.swift", "Sources/App/Deep/y.swift"], vec!["Sources"], true),
        ("only outside file", false, false, vec!["Sources/App/x.swift", "Sources/App/Deep/y.swift", "Other/z.swift"], vec!["Other/z.swift"], false),
    ] {
        let repo = fake_copy(&listed);
        let nested = if params { "disabled_rules: cyclomatic_complexity\n" } else if explicit || name == "refusal" { "disabled_rules: force_cast\n" } else { "disabled_rules: a\n" };
        let mut files = FakeFiles::new()
            .with_file(folder.join("Sources/App/.swiftlint.yml"), nested)
            .with_file(folder.join("lint.yml"), "");
        for path in listed {
            files = files.with_file(folder.join(path), "");
        }
        let only: Vec<_> = only.iter().map(|path| RelPath::new(path)).collect();
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        let mut rule = Rule::new("casts", Engine::SwiftLint, if params { "cyclomatic_complexity" } else { "force_cast" });
        if explicit { rule.config = Some("lint.yml".into()); }
        if params { rule.params.insert("max_complexity".into(), 7.into()); }
        let prior = Uncertain { rule: "prior".into(), engine: Engine::Git, path: RelPath::new("prior"), why: "prior".into() };
        let uncertain = Cell::new(vec![prior.clone()]);
        let got = check_host(ports, None, |host| {
            let run = |_: &Cmd| Ok(Output { code: Some(0), stdout: b"[]".to_vec(), stderr: vec![] });
            (SWIFTLINT.run)(&SWIFTLINT, &rule, folder, &Host { run: &run, uncertain: &uncertain, only: &only, ..*host })
        });
        if name == "refusal" {
            let config = Path::new("Sources/App/.swiftlint.yml");
            assert_eq!(got, Err(crate::types::Stop::Failed { code: None, stderr: format!("{}: line 1: `disabled_rules` turns off `force_cast`, and swiftlint applies a nested config's `disabled_rules` even under --only-rule; exceptions go in the rule file", config.display()) }), "{name}");
        } else {
            assert_eq!(got, Ok(vec![]), "{name}");
        }
        let mut want = vec![prior];
        if expected {
            want.push(Uncertain { rule: "casts".into(), engine: Engine::SwiftLint, path: RelPath::new("Sources/App/.swiftlint.yml"), why: "disables a; cctao cannot tell whether one is another name SwiftLint accepts for force_cast, so files under Sources/App may not be checked for it".into() });
        }
        assert_eq!(uncertain.into_inner(), want, "{name}");
    }
}

#[test]
fn run_swiftlint_writes_no_uncertainty_when_the_run_fails() {
    use crate::types::{Stop, Uncertain};
    use std::cell::Cell;

    let folder = Path::new(FAKE_TOP);
    let repo = fake_copy(&["Sources/App/x.swift"]);
    let files = FakeFiles::new()
        .with_file(folder.join("Sources/App/.swiftlint.yml"), "disabled_rules: a\n")
        .with_file(folder.join("Sources/App/x.swift"), "");
    let rule = Rule::new("casts", Engine::SwiftLint, "force_cast");
    let prior = Uncertain { rule: "prior".into(), engine: Engine::Git, path: RelPath::new("prior"), why: "prior".into() };
    let nested = Uncertain { rule: "casts".into(), engine: Engine::SwiftLint, path: RelPath::new("Sources/App/.swiftlint.yml"), why: "disables a; cctao cannot tell whether one is another name SwiftLint accepts for force_cast, so files under Sources/App may not be checked for it".into() };
    for (name, code, stdout, stderr, expected, want) in [
        ("success", 0, "[]", "", Ok(vec![]), vec![prior.clone(), nested]),
        (
            "failed run", 1, "garbage", "Error: bad config",
            Err(Stop::Failed { code: Some(1), stderr: "Error: bad config".into() }), vec![prior.clone()],
        ),
    ] {
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        let uncertain = Cell::new(vec![prior.clone()]);
        let got = check_host(ports, None, |host| {
            let run = |_: &Cmd| Ok(Output { code: Some(code), stdout: stdout.into(), stderr: stderr.into() });
            (SWIFTLINT.run)(&SWIFTLINT, &rule, folder, &Host { run: &run, uncertain: &uncertain, ..*host })
        });
        assert_eq!(got, expected, "{name}");
        assert_eq!(uncertain.into_inner(), want, "{name}");
    }
}

#[test]
fn run_swiftlint_appends_only_covered_swift_files_to_the_check() {
    let folder = Path::new(FAKE_TOP);
    let helper = Entry { args: &["version"], pick: Pick::None, ..SWIFTLINT };
    for (name, entry, paths, config, expected) in [
        (
            "sorted after config", &SWIFTLINT, &["Src/B.swift", "Src/A.swift"][..], Some("lint.yml"),
            &["lint", "--reporter", "json", "--quiet", "--only-rule=force_cast", "--config=lint.yml",
                "./Src/A.swift", "./Src/B.swift"][..],
        ),
        (
            "uncovered file left out", &SWIFTLINT, &["Src/B.swift", "Other.swift", "Src/A.swift"][..], Some("lint.yml"),
            &["lint", "--reporter", "json", "--quiet", "--only-rule=force_cast", "--config=lint.yml",
                "./Src/A.swift", "./Src/B.swift"][..],
        ),
        ("helper", &helper, &["Src/A.swift"], None, &["version"]),
    ] {
        let repo = fake_copy(paths);
        let mut files = FakeFiles::new().with_folder(folder.join("Src"));
        for path in paths {
            files = files.with_file(folder.join(path), "");
        }
        let mut rule = Rule::new("casts", Engine::SwiftLint, "force_cast");
        rule.config = config.map(String::from);
        rule.paths = vec!["Src/*".into()];
        rule.scope = Scope::build(&rule.paths, &[], None).unwrap();
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        let commands = RefCell::new(Vec::new());
        let run = |cmd: &Cmd| {
            commands.borrow_mut().push(cmd.args.clone());
            Ok(Output { code: Some(0), stdout: b"[]".to_vec(), stderr: Vec::new() })
        };
        let got = check_host(ports, None, |host| {
            let only = [RelPath::new("Src/B.swift")];
            (entry.run)(entry, &rule, folder, &Host { run: &run, only: &only, ..*host })
        });
        assert_eq!(got, Ok(Vec::new()), "{name}");
        assert_eq!(commands.into_inner(), vec![expected.iter().map(OsString::from).collect::<Vec<_>>()], "{name}");
    }
}
