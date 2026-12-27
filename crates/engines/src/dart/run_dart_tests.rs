// codechi:test zut
use super::{run_dart, DART};
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::host::Host;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{FileError, Output, ProcError, RepoError};
use ports_fakes::{FakeFiles, FilesOp, RepoCall};
use rules::{Engine, RelPath, Rule};
use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::path::Path;

#[test]
fn run_dart_failed_look_fails_the_rule() {
    let top = Path::new(FAKE_TOP);
    let child = top.join("child");
    let package = || FakeFiles::new().with_folder(&child).with_file(top.join("pubspec.yaml"), "name: app\n");
    let answers = [include_str!("fixtures/probe_diagnostic.txt"), include_str!("fixtures/missing_packages.txt")];
    for (name, folder, files, launches, why) in [
        (
            "pubspec root", child.as_path(),
            package().with_failing_call(FilesOp::ReadInfo, 1, FileError::Other("permission denied".into())), 0,
            if cfg!(windows) {
                r"C:/work\child\pubspec.yaml: cctao cannot read it: permission denied; exceptions go in the rule file"
            } else {
                "/work/child/pubspec.yaml: cctao cannot read it: permission denied; exceptions go in the rule file"
            },
        ),
        (
            "package config", top, package().with_unreadable_folder(top.join(".dart_tool")), 2,
            if cfg!(windows) {
                r"C:/work\.dart_tool\package_config.json: cctao cannot read it: permission denied; exceptions go in the rule file"
            } else {
                "/work/.dart_tool/package_config.json: cctao cannot read it: permission denied; exceptions go in the rule file"
            },
        ),
    ] {
        let repo = fake_copy(&[]);
        let ran = Cell::new(0);
        let run = |_: &ports::Cmd| {
            let index = ran.replace(ran.get() + 1);
            Ok(Output { code: Some(2), stdout: answers[index].as_bytes().to_vec(), stderr: vec![] })
        };
        let host = Host {
            ports: EnginePorts { files: &files, repo: &repo, ..fake_ports() },
            run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
        };
        let rule = Rule::new("r", Engine::Dart, "unused_local_variable");
        let got = run_dart(&DART, &rule, folder, &host);
        assert_eq!(got, Err(Stop::Failed { code: None, stderr: why.into() }), "{name}");
        assert_eq!(ran.get(), launches, "{name}");
    }
}

#[test]
fn run_dart_stops_at_the_first_failure_and_narrows_only_analysis() {
    let folder = Path::new(FAKE_TOP);
    let rule = Rule::new("r", Engine::Dart, "unused_local_variable");
    let diagnostic = Some((2, include_str!("fixtures/probe_diagnostic.txt")));
    let paths = [RelPath::new("lib/a.dart"), RelPath::new("bin/main.dart")];
    let whole = ["--suppress-analytics", "analyze", "--format", "machine", "."].map(OsString::from);
    for (name, repo_error, file_error, answers, only, expected) in [
        ("repo top fails", true, None, vec![], &[][..], Err(None)),
        ("probe folder fails", false, Some(FilesOp::MakeTempDir), vec![], &[], Err(None)),
        ("probe write fails", false, Some(FilesOp::WriteNewFile), vec![], &[], Err(None)),
        ("probe launch fails", false, None, vec![None], &[], Err(None)),
        ("probe exit 1", false, None, vec![Some((1, ""))], &[], Err(Some(1))),
        ("analysis launch fails", false, None, vec![diagnostic, None], &[], Err(None)),
        ("unreadable analysis", false, None, vec![diagnostic, Some((3, "malformed"))], &[], Err(Some(3))),
        ("only analysis narrows", false, None, vec![diagnostic, Some((0, ""))], &paths, Ok(())),
    ] {
        let mut repo = fake_copy(&[]);
        if repo_error {
            repo = repo.with_failure(RepoCall::Top, RepoError::NotAWorkingCopy);
        }
        let mut files = FakeFiles::new().with_folder(folder).with_file(folder.join("pubspec.yaml"), "name: app\n");
        if let Some(op) = file_error {
            files = files.with_failing_call(op, 1, FileError::Outside);
        }
        let calls = RefCell::new(Vec::new());
        let host = Host {
            ports: EnginePorts { files: &files, repo: &repo, ..fake_ports() },
            run: &|cmd| {
                let index = calls.borrow().len();
                calls.borrow_mut().push(cmd.args.clone());
                assert_eq!(cmd.cwd.as_deref() == Some(folder), index == 1, "{name}");
                match answers.get(index).unwrap_or_else(|| panic!("{name}: unexpected launch")) {
                    Some((code, text)) => Ok(Output { code: Some(*code), stdout: text.as_bytes().to_vec(), stderr: vec![] }),
                    None => Err(ProcError::Spawn { program: "dart".into(), io: std::io::Error::other("denied") }),
                }
            },
            on_path: &|_| unreachable!(), raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(),
            base: None, only, settings: &[],
        };
        let result = run_dart(&DART, &rule, folder, &host);
        let calls = calls.borrow();
        assert_eq!(calls.len(), answers.len(), "{name}");
        if let Some(probe) = calls.first() {
            assert_eq!(probe.as_slice(), &whole, "{name}");
        }
        match expected {
            Ok(()) => {
                assert_eq!(result, Ok(vec![]), "{name}");
                let analysis = ["--suppress-analytics", "analyze", "--format", "machine", "./lib/a.dart", "./bin/main.dart"];
                assert_eq!(calls[1], analysis.map(OsString::from), "{name}");
            }
            Err(expected_code) => {
                let stop = result.expect_err(name);
                if !repo_error {
                    assert!(matches!(stop, Stop::Failed { code, .. } if code == expected_code), "{name}: {stop:?}");
                }
            }
        }
    }
}

#[test]
fn run_dart_keeps_analysis_batch_order_after_one_probe() {
    let case = "two 17,000-character Dart names exceed 32,767";
    let folder = Path::new(FAKE_TOP);
    let files = FakeFiles::new().with_folder(folder).with_file(folder.join("pubspec.yaml"), "name: app\n");
    let repo = fake_copy(&[]);
    let names = [format!("{}.dart", "z".repeat(17_000)), format!("{}.dart", "a".repeat(17_000))];
    let only = names.each_ref().map(|name| RelPath::new(name));
    let answers = [
        include_str!("fixtures/probe_diagnostic.txt").to_string(),
        format!("WARNING|STATIC_WARNING|UNUSED_LOCAL_VARIABLE|{}|8|2|1|first\n", names[0]),
        format!("WARNING|STATIC_WARNING|UNUSED_LOCAL_VARIABLE|{}|3|1|1|second\n", names[1]),
    ];
    let seen = RefCell::new(Vec::new());
    let host = Host {
        ports: EnginePorts { files: &files, repo: &repo, ..fake_ports() },
        run: &|cmd| {
            let index = seen.borrow().len();
            seen.borrow_mut().push(cmd.args[4..].to_vec());
            Ok(Output { code: Some(2), stdout: answers[index].as_bytes().to_vec(), stderr: vec![] })
        },
        on_path: &|_| false, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &only, settings: &[],
    };
    let rule = Rule::new("r", Engine::Dart, "unused_local_variable");
    let hits = run_dart(&DART, &rule, folder, &host).unwrap();
    assert_eq!(seen.into_inner(), [
        vec![OsString::from(".")], vec![OsString::from(format!("./{}", names[0]))], vec![OsString::from(format!("./{}", names[1]))],
    ], "{case}");
    assert_eq!(hits, vec![
        crate::Hit { path: only[0].clone(), line: Some(8), col: Some(2), what: "first".into() },
        crate::Hit { path: only[1].clone(), line: Some(3), col: Some(1), what: "second".into() },
    ], "{case}");
}
