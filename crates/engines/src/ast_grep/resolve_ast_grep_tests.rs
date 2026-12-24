// codechi:test zut
use super::{resolve_ast_grep, AST_GREP};
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::host::Host;
use crate::types::{Hit, Stop};
use crate::EnginePorts;
use ports::{FileError, Files, Output, ProcError};
use ports_fakes::{FakeFiles, FilesOp};
use rules::{Engine, RelPath, Rule};
use std::cell::Cell;
use std::path::Path;

#[test]
fn resolve_ast_grep_cases() {
    let folder = Path::new(FAKE_TOP);
    let repo = fake_copy(&["pkg/die.py", "other.py"]);
    let rule = Rule::new("names", Engine::AstGrep, "names.yml");
    let filled = "id: names\nlanguage: Python\nrule:\n  pattern: 'def $NAME($$$): $$$'\n";
    let config = |text: &str| FakeFiles::new().with_file(folder.join("cfg.json"), text);
    let valid = r#"{"resolve":[{"language":"python","call":"host.<name>","to":["pkg/<name>.py"]}]}"#;
    let failed = |stderr: &str| Err(Stop::Failed { code: None, stderr: stderr.into() });
    let output = |stdout: &[u8]| Some(Ok(Output { code: Some(0), stdout: stdout.to_vec(), stderr: vec![] }));
    let rows = [
        (
            "absent config", FakeFiles::new(), None,
            Err(Stop::NoFiles { why: "cfg.json declares no resolve entries".into() }),
        ),
        (
            "unreadable config", FakeFiles::new().with_file(folder.join("cfg.json"), [0xff]), None,
            failed("cannot read resolve config cfg.json: cannot read ast-grep rule cfg.json: not UTF-8 text"),
        ),
        (
            "invalid declaration", config(r#"{"resolve":[{"language":"rust"}]}"#), None,
            Ok(vec![Hit {
                path: RelPath::new("cfg.json"), line: None, col: None,
                what: "resolve entry 1: language rust is not python; Ting skips it".into(),
            }]),
        ),
        (
            "no declared file",
            config(r#"{"resolve":[{"language":"python","call":"host.<name>","to":["lib/<name>.py"]}]}"#),
            None, Ok(vec![]),
        ),
        (
            "one declared file", config(valid),
            output(br#"{"file":"pkg/die.py","range":{"start":{"line":2}},"metaVariables":{"single":{"NAME":{"text":"other"}}}}"#),
            Ok(vec![Hit {
                path: RelPath::new("pkg/die.py"), line: Some(3), col: None,
                what: "resolve entry 1 (host.<name>) declares die here, but the file defines other".into(),
            }]),
        ),
        (
            "temp write failed",
            config(valid).with_failing_call(FilesOp::MakeTempFile, 1, FileError::Other("disk full".into())),
            None, failed("cannot write the filled ast-grep rule names.yml: disk full"),
        ),
        (
            "run failed", config(valid), Some(Err(ProcError::NotFound { program: "ast-grep".into() })),
            Err(Stop::NotOnPath { program: "ast-grep".into() }),
        ),
        (
            "malformed output", config(valid), output(b"oops"),
            Err(Stop::Failed {
                code: Some(0), stderr: "ast-grep output is not JSON match lines (exit Some(0)): oops".into(),
            }),
        ),
    ];
    for (label, fs, answer, want) in rows {
        let files = fs.with_file(folder.join("pkg/die.py"), "\n\ndef other(): pass\n")
            .with_file(folder.join("other.py"), "pass\n");
        let pending = Cell::new(answer);
        let host = Host {
            ports: EnginePorts { files: &files, repo: &repo, ..fake_ports() },
            run: &|cmd| {
                let result = pending.take().unwrap_or_else(|| panic!("{label}: unexpected command"));
                assert_eq!(cmd.program, "ast-grep", "{label}");
                assert_eq!(cmd.args[..4], ["scan", "--custom-languages", "ignore", "--rule"], "{label}");
                assert_eq!(files.read_text(Path::new(&cmd.args[4])).as_deref(), Ok(filled), "{label}");
                assert_eq!(cmd.args[5..], ["--json=stream", "./pkg/die.py"], "{label}");
                result
            },
            on_path: &|_| panic!("{label}: unexpected lookup"),
            raw_chars: &Cell::new(None),
            skipped: &Default::default(),
            base: None,
            only: &[],
        };
        assert_eq!(resolve_ast_grep(&AST_GREP, &rule, folder, &host, filled, "cfg.json"), want, "{label}");
        assert!(pending.take().is_none(), "{label}: missing command");
    }
}
