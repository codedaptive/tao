// codechi:test zut

use super::{run_markdownlint_with, MARKDOWNLINT};
use crate::host::Host;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{Cmd, FileError, Files, Output, ProcError};
use ports_fakes::{FakeFiles, FilesOp};
use rules::{RelPath, RuleFile};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

const FOLDER: &str = "/no/such/engines-zut-markdownlint";

#[test]
fn run_markdownlint_with_cases() {
    let git_failed = Stop::Failed { code: None, stderr: "not a working copy".into() };
    let off = ("docs/.markdownlint.json", "{\"MD013\": false}");
    let off_name = Path::new("docs").join(".markdownlint.json").display().to_string();
    let other_options = ("other/.markdownlint-cli2.jsonc", "{}");
    let rows: [(&str, &str, &str, &[&str], Result<Vec<&str>, Stop>, &[(&str, &str)], &str, &str); 9] = [
        ("listing error", "MD013", "", &[], Err(git_failed), &[], "failed", "not a working copy"),
        ("no file in paths", "MD013", "paths = [\"docs/**\"]\n", &[], Ok(vec!["a.md"]), &[], "no-files", "no file its engine checks"),
        ("options file", "MD013", "", &[], Ok(vec!["a.md"]), &[(".markdownlint-cli2.yaml", "fix: true\n")], "failed",
            ".markdownlint-cli2.yaml"),
        ("unlisted check", "MD999", "", &[], Ok(vec!["a.md"]), &[], "not-listed", "MD999"),
        ("config off", "MD013", "", &[], Ok(vec!["docs/b.md"]), &[off], "not-available", off_name.as_str()),
        ("only files in paths reach the configs", "MD013", "paths = [\"docs/**\"]\n", &[], Ok(vec!["other/a.md", "docs/b.md"]),
            &[other_options, off], "not-available", off_name.as_str()),
        ("without only, every file reaches the configs", "MD013", "", &[], Ok(vec!["other/a.md", "docs/b.md"]),
            &[other_options, off], "failed", ".markdownlint-cli2.jsonc"),
        ("only files under only reach the configs", "MD013", "", &["docs"], Ok(vec!["other/a.md", "docs/b.md"]),
            &[other_options, off], "not-available", off_name.as_str()),
        ("no file under only", "MD013", "", &["notes"], Ok(vec!["other/a.md", "docs/b.md"]), &[other_options, off],
            "no-files", "no file of the rule under the paths given"),
    ];
    for (label, check, extra, only, listed, present, kind, token) in rows {
        let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"markdownlint\"\ncheck = \"{check}\"\nfix = \"f\"\n{extra}");
        let rule = RuleFile::parse(&text, Path::new(FOLDER)).unwrap().rules.remove(0);
        let present: Vec<(PathBuf, &str)> = present.iter().map(|(path, text)| (Path::new(FOLDER).join(path), *text)).collect();
        let list = |_: &Path| listed.clone().map(|files| files.into_iter().map(PathBuf::from).collect());
        let is_file = |path: &Path| Ok(present.iter().any(|(known, _)| known == path));
        let read = |path: &Path| {
            present.iter().find(|(known, _)| known == path).map(|(_, text)| text.to_string()).ok_or(FileError::NotFound)
        };
        let ran = RefCell::new(Vec::new());
        let host_run = |cmd: &Cmd| -> Result<Output, ProcError> {
            ran.borrow_mut().push(cmd.clone());
            Ok(Output { code: Some(0), stdout: b"[]".to_vec(), stderr: Vec::new() })
        };
        let raw_chars = Cell::new(None);
        let only: Vec<RelPath> = only.iter().map(|path| RelPath::new(path)).collect();
        let host = Host {
            ports: crate::fake_ports::fake_ports(), run: &host_run, on_path: &|_| true, raw_chars: &raw_chars,
            skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &only, settings: &[],
        };
        let got = run_markdownlint_with(&list, &is_file, &read, &MARKDOWNLINT, &rule, Path::new(FOLDER), &host);
        let said = match (&got, kind) {
            (Err(Stop::Failed { code: _, stderr }), "failed") => stderr,
            (Err(Stop::NoFiles { why }), "no-files") => why,
            (Err(Stop::NotListed { said }), "not-listed") => said,
            (Err(Stop::NotAvailable { why }), "not-available") => why,
            _ => panic!("{label}: expected {kind}, got {got:?}"),
        };
        assert!(said.contains(token), "{label}: {token:?} not in {said:?}");
        assert!(ran.borrow().is_empty(), "{label}: ran {:?}", ran.borrow());
        assert_eq!(raw_chars.get(), None, "{label}");
    }

    let folder = Path::new(FOLDER);
    let text = "version = 1\n[[rule]]\nid = 'r'\nengine = 'markdownlint'\ncheck = 'MD013'\nfix = 'f'\n";
    let file = RuleFile::parse(text, folder).unwrap();
    let clean = Output { code: Some(0), stdout: b"[]".to_vec(), stderr: vec![] };
    let runs = [
        (
            "options write failure",
            FakeFiles::new().with_failing_call(FilesOp::WriteNewFile, 1, FileError::Other("quota exceeded".into())),
            Ok(clean.clone()), false,
            Err(Stop::Failed { code: None, stderr: "cannot write cctao's markdownlint-cli2 options module: quota exceeded".into() }),
        ),
        ("sorted files with options", FakeFiles::new(), Ok(clean), true, Ok(vec![])),
        (
            "execution failure discards options", FakeFiles::new(),
            Err(ProcError::NotFound { program: "missing-cli".into() }), true,
            Err(Stop::NotOnPath { program: "missing-cli".into() }),
        ),
        (
            "malformed output with diagnostics", FakeFiles::new(),
            Ok(Output { code: Some(2), stdout: b"not JSON".to_vec(), stderr: b"invalid settings".to_vec() }), true,
            Err(Stop::Failed { code: Some(2), stderr: "invalid settings".into() }),
        ),
    ];
    for (label, files, answer, should_run, expected) in runs {
        let module = RefCell::new(None);
        let run = |cmd: &Cmd| {
            assert_eq!(cmd.args.len(), 5, "{label}");
            assert_eq!(cmd.args[..2], ["--no-globs", "--config"], "{label}");
            assert_eq!(cmd.args[3..], [":a.md", ":b.md"], "{label}");
            let path = Path::new(&cmd.args[2]);
            assert!(path.ends_with("cctao.markdownlint-cli2.cjs"), "{label}");
            assert!(files.read_text(path).unwrap().contains("noInlineConfig: true"), "{label}");
            assert_eq!(module.replace(Some(path.to_path_buf())), None, "{label}");
            answer.as_ref().cloned().map_err(crate::proc_error_copy::proc_error_copy)
        };
        let host = Host {
            ports: EnginePorts { files: &files, ..crate::fake_ports::fake_ports() }, run: &run,
            on_path: &|_| true, raw_chars: &Cell::new(None),
            skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
        };
        let got = run_markdownlint_with(
            &|_| Ok(vec!["b.md".into(), "a.md".into()]), &|_| Ok(false), &|_| Err(FileError::NotFound),
            &MARKDOWNLINT, &file.rules[0], folder, &host,
        );
        assert_eq!(got, expected, "{label}");
        assert_eq!(module.borrow().is_some(), should_run, "{label}");
        if let Some(path) = module.into_inner() {
            assert_eq!(files.read_text(&path), Err(FileError::NotFound), "{label}");
        }
    }
}

#[test]
fn run_markdownlint_with_batches_in_order() {
    let long = "a".repeat(17_000);
    let names = [format!("{long}1.md"), format!("{long}2.md")];
    let calls = Cell::new(0);
    let run = |cmd: &Cmd| {
        let path = &names[calls.get()];
        assert_eq!(cmd.args.len(), 4, "two 17,000-character names exceed 32,767");
        assert_eq!(cmd.args[3], format!(":{path}").as_str());
        calls.set(calls.get() + 1);
        let stdout = serde_json::json!([{
            "fileName": path, "lineNumber": 1, "ruleNames": ["MD013"], "ruleDescription": "long"
        }]).to_string().into_bytes();
        Ok(Output { code: Some(1), stdout, stderr: vec![] })
    };
    let rule = rules::Rule::new("r", rules::Engine::Markdownlint, "MD013");
    crate::check_host::check_host(crate::fake_ports::fake_ports(), None, |host| {
        let hits = run_markdownlint_with(
            &|_| Ok(vec![PathBuf::from(&names[1]), PathBuf::from(&names[0])]), &|_| Ok(false), &|_| Err(FileError::NotFound),
            &MARKDOWNLINT, &rule, Path::new(FOLDER), &Host { run: &run, ..*host },
        ).unwrap();
        assert_eq!(calls.get(), 2);
        assert_eq!(hits.iter().map(|hit| hit.path.as_str()).collect::<Vec<_>>(), names.each_ref().map(String::as_str));
    });
}
