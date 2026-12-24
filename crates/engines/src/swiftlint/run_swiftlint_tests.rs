// codechi:test zut
use super::SWIFTLINT;
use crate::check_host::check_host;
use crate::entry::{Entry, Pick};
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::host::Host;
use crate::EnginePorts;
use ports::{Cmd, Output};
use ports_fakes::FakeFiles;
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
