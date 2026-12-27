// codechi:test zit
use crate::entry::TempDir;
use crate::host::Host;
use crate::run_rules_listed::run_rules_listed;
use crate::types::Stop;
use procio::{Cmd, Output, ProcError};
use rules::{Engine, Finding, Kind, RelPath, Rule, RuleFile, RuleOutcome, Severity};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

const OUTPUT: &str = r#"[{"fileName":"a.md","lineNumber":1,"ruleNames":["MD013"],"ruleDescription":"long"},{"fileName":"a.md","lineNumber":2,"ruleNames":["MD012"],"ruleDescription":"blank"},{"fileName":"a.md","lineNumber":3,"ruleNames":["MD047"],"ruleDescription":"end"}]"#;

#[test]
fn run_rules_listed_markdownlint_shares_one_counted_run() {
    let folder = TempDir::write(&host::Disk, "markdownlint-group", "a.md", "").unwrap();
    let file = RuleFile::parse(r#"version = 1
[[rule]]
id = "long"
engine = "markdownlint"
check = "MD013"
fix = "shorten"
[[rule]]
id = "blank"
engine = "markdownlint"
check = "MD012"
fix = "remove"
[[rule]]
id = "end"
engine = "markdownlint"
check = "MD047"
fix = "newline"
"#, &folder.path).unwrap();
    let commands = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| -> Result<Output, ProcError> {
        commands.borrow_mut().push(cmd.clone());
        Ok(Output { code: Some(1), stdout: OUTPUT.as_bytes().to_vec(), stderr: Vec::new() })
    };
    let host = Host {
        ports: crate::disk_ports::disk_ports(),
        run: &run, on_path: &|_| true, raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let hits = |rule: &Rule, folder: Result<&Path, &Stop>, host: &Host| {
        crate::markdownlint_cli2::run_markdownlint_with(
            &|_| Ok(vec![PathBuf::from("a.md")]),
            &|_| Ok(false),
            &|_| Err(ports::FileError::NotFound),
            &crate::markdownlint_cli2::MARKDOWNLINT,
            rule,
            folder.unwrap(),
            host,
        )
    };
    let got = run_rules_listed(&file, Ok(&folder.path), &[], &host, &[], Ok(None), Ok(None), &hits, &|_, _, _| Ok(Vec::new()));
    assert_eq!(commands.borrow().len(), 1);
    assert_eq!(got.iter().map(|run| run.raw_chars).collect::<Vec<_>>(), vec![Some(243), None, None]);
    for (run, (id, line, what, fix)) in got.iter().zip([
        ("long", 1, "MD013 long", "shorten"),
        ("blank", 2, "MD012 blank", "remove"),
        ("end", 3, "MD047 end", "newline"),
    ]) {
        assert_eq!(run.rule, id);
        assert_eq!(run.outcome, RuleOutcome::Findings(vec![Finding::new(
            id, (Engine::Markdownlint, Kind::Quality, Severity::Error), RelPath::new("a.md"), line, None, what, fix,
        )]));
    }
    assert_eq!(got.len(), 3);
}

#[test]
fn run_rules_listed_markdownlint_shares_scoped_and_unscoped_rules() {
    const SCOPED_OUTPUT: &str = r#"[{"fileName":"a.md","lineNumber":1,"ruleNames":["MD013"],"ruleDescription":"long"},{"fileName":"docs/b.md","lineNumber":1,"ruleNames":["MD013"],"ruleDescription":"long"},{"fileName":"a.md","lineNumber":2,"ruleNames":["MD012"],"ruleDescription":"blank"},{"fileName":"docs/b.md","lineNumber":2,"ruleNames":["MD012"],"ruleDescription":"blank"},{"fileName":"a.md","lineNumber":3,"ruleNames":["MD047"],"ruleDescription":"end"},{"fileName":"docs/b.md","lineNumber":3,"ruleNames":["MD047"],"ruleDescription":"end"}]"#;
    let folder = TempDir::write(&host::Disk, "markdownlint-scoped-group", "a.md", "").unwrap();
    let file = RuleFile::parse(r#"version = 1
[[rule]]
id = "end"
engine = "markdownlint"
check = "MD047"
fix = "newline"
paths = ["docs/**"]
[[rule]]
id = "long"
engine = "markdownlint"
check = "MD013"
fix = "shorten"
[[rule]]
id = "blank"
engine = "markdownlint"
check = "MD012"
fix = "remove"
"#, &folder.path).unwrap();
    let commands = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| -> Result<Output, ProcError> {
        commands.borrow_mut().push(cmd.clone());
        Ok(Output { code: Some(1), stdout: SCOPED_OUTPUT.as_bytes().to_vec(), stderr: Vec::new() })
    };
    let host = Host {
        ports: crate::disk_ports::disk_ports(),
        run: &run, on_path: &|_| true, raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let hits = |rule: &Rule, folder: Result<&Path, &Stop>, host: &Host| {
        crate::markdownlint_cli2::run_markdownlint_with(
            &|_| Ok(vec![PathBuf::from("a.md"), PathBuf::from("docs/b.md")]),
            &|_| Ok(false),
            &|_| Err(ports::FileError::NotFound),
            &crate::markdownlint_cli2::MARKDOWNLINT,
            rule,
            folder.unwrap(),
            host,
        )
    };
    let got = run_rules_listed(&file, Ok(&folder.path), &[], &host, &[], Ok(None), Ok(None), &hits, &|_, _, _| Ok(Vec::new()));
    let commands = commands.borrow();
    assert_eq!(commands.len(), 1);
    let args = commands[0].args.iter().map(|arg| arg.to_string_lossy()).filter(|arg| arg.starts_with(':')).collect::<Vec<_>>();
    assert_eq!(args, [":a.md", ":docs/b.md"]);
    assert_eq!(got.iter().map(|run| run.raw_chars).collect::<Vec<_>>(), vec![Some(501), None, None]);
    assert_eq!(got.len(), 3);
    for (run, (id, line, what, fix, paths)) in got.iter().zip([
        ("end", 3, "MD047 end", "newline", &["docs/b.md"][..]),
        ("long", 1, "MD013 long", "shorten", &["a.md", "docs/b.md"][..]),
        ("blank", 2, "MD012 blank", "remove", &["a.md", "docs/b.md"][..]),
    ]) {
        assert_eq!(run.rule, id);
        assert_eq!(run.outcome, RuleOutcome::Findings(paths.iter().map(|path| Finding::new(
            id, (Engine::Markdownlint, Kind::Quality, Severity::Error), RelPath::new(path), line, None, what, fix,
        )).collect()));
    }
}
