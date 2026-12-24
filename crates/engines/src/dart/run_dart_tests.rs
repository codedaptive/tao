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
            on_path: &|_| unreachable!(), raw_chars: &Cell::new(None), skipped: &Default::default(),
            base: None, only,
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
