// codechi:test zut

use crate::entry::entry_cmd;
use crate::entry_of::entry_of;
use crate::host::Host;
use crate::ruff::hits_without_settings;
use crate::run_rules_listed::run_rules_listed;
use crate::types::{Hit, NotAvailableCause, RuleRun, Stop};
use procio::{Cmd, Output, ProcError};
use rules::{Engine, Finding, Kind, RelPath, Rule, RuleFile, RuleOutcome, Severity};
use std::cell::{Cell, RefCell};
use std::ffi::OsStr;
use std::path::Path;
use std::rc::Rc;

#[test]
fn run_rules_listed_keeps_each_lone_rules_uncertainty() {
    use crate::types::Uncertain;
    let text = "version = 1\n[[rule]]\nid = 'a'\nengine = 'swiftlint'\ncheck = 'force_cast'\npaths = ['**/*.swift']\nconfig = 'a.yml'\nfix = 'f'\n[[rule]]\nid = 'b'\nengine = 'swiftlint'\ncheck = 'force_try'\npaths = ['**/*.swift']\nconfig = 'b.yml'\nfix = 'f'\n[[rule]]\nid = 'c'\nengine = 'swiftlint'\ncheck = 'todo'\npaths = ['**/*.swift']\nconfig = 'c.yml'\nfix = 'f'\n";
    let file = RuleFile::parse(text, Path::new(FOLDER)).unwrap();
    let uncertain = Cell::new(vec![Uncertain { rule: "prior".into(), engine: Engine::Git, path: RelPath::new("prior"), why: "prior".into() }]);
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &no_run, on_path: &|_| true,
        raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &uncertain, base: None, only: &[], settings: &[] };
    let hits = |rule: &Rule, _: Result<&Path, &Stop>, host: &Host| {
        if rule.id != "b" {
            let mut entries = host.uncertain.take();
            entries.push(Uncertain { rule: rule.id.clone(), engine: Engine::SwiftLint, path: RelPath::new("Sources/.swiftlint.yml"), why: "nested".into() });
            host.uncertain.set(entries);
        }
        Ok(vec![])
    };
    let got = run_rules_listed(&file, Ok(Path::new(FOLDER)), &[], &host, &[], Ok(None), Ok(None), &hits, &|_, _, _| Ok(vec![]));
    assert_eq!(got.len(), 3);
    assert_eq!(got[0].uncertain, vec![Uncertain { rule: "a".into(), engine: Engine::SwiftLint, path: RelPath::new("Sources/.swiftlint.yml"), why: "nested".into() }]);
    assert_eq!(got[1].uncertain, vec![]);
    assert_eq!(got[2].uncertain, vec![Uncertain { rule: "c".into(), engine: Engine::SwiftLint, path: RelPath::new("Sources/.swiftlint.yml"), why: "nested".into() }]);
}

#[test]
fn run_rules_listed_lists_git_once_per_command() {
    let folder = Path::new(crate::fake_top::FAKE_TOP);
    let text = "version = 1\n\
[[rule]]\nid = 'a'\nengine = 'ast-grep'\ncheck = 'names.yml'\nfix = 'f'\n\
[[rule]]\nid = 'b'\nengine = 'ast-grep'\ncheck = 'names.yml'\nfix = 'f'\n\
[[rule]]\nid = 'c'\nengine = 'ast-grep'\ncheck = 'other.yml'\nfix = 'f'\n";
    let rows: [(&str, &[&str], u64); 2] = [
        ("lone rule", &["c"], 1),
        ("shared group and a lone rule", &["a", "b", "c"], 1),
    ];
    let mut failed = Vec::new();
    for (label, ids, expected) in rows {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let repo = crate::fake_copy::fake_copy(&["src/a.js"]);
            let files = ports_fakes::FakeFiles::new()
                .with_file(folder.join("names.yml"), "id: names\nlanguage: JavaScript\nrule:\n  pattern: foo()\n")
                .with_file(folder.join("other.yml"), "id: other\nlanguage: JavaScript\nrule:\n  pattern: foo()\n")
                .with_file(folder.join("src/a.js"), "foo();\n");
            let mut file = RuleFile::parse(text, folder).unwrap();
            file.rules.retain(|rule| ids.contains(&rule.id.as_str()));
            let host = Host {
                ports: crate::EnginePorts { repo: &repo, files: &files, ..crate::fake_ports::fake_ports() },
                run: &|_| Ok(Output { code: Some(0), stdout: vec![], stderr: vec![] }),
                on_path: &|program| program == "ast-grep", raw_chars: &Cell::new(None),
                skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
            };
            let got = run_rules_listed(
                &file, Ok(folder), &[], &host, &[], Ok(None), Ok(None),
                &|rule, folder, host| crate::engine_hits::engine_hits(rule, folder, host, &[]),
                &|_, _, _| Ok(Vec::new()),
            );
            assert_eq!(got.len(), ids.len(), "{label}");
            for run in got {
                assert_eq!(run.outcome, RuleOutcome::Findings(vec![]), "{label}");
            }
            assert_eq!(repo.calls(ports_fakes::RepoCall::TrackedEntries), expected, "{label}");
            assert_eq!(repo.calls(ports_fakes::RepoCall::Top), 1, "{label}");
        }));
        if result.is_err() {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

const FOLDER: &str = "/engines-zut-run-rules-listed";
const ABS: &str = if cfg!(windows) { "C:/abs/names.yml" } else { "/abs/names.yml" };

const RULES: &str = r#"version = 1
owner = "repo"
[[rule]]
id = "first"
engine = "ruff"
check = "E711"
paths = ["src/**"]
fix = "f"
[[rule]]
id = "elsewhere"
engine = "ruff"
check = "F401"
paths = ["lib/**"]
fix = "g"
[[rule]]
id = "third"
engine = "ruff"
check = "E501"
paths = ["src/**"]
fix = "h"
"#;

const E711: &str = r#"[{"code":"E711","filename":"src/a.py","location":{"row":1,"column":4},"message":"none"}]"#;

const WHY: &str = "its paths match no file in the rule file's folder";

fn files() -> Vec<RelPath> {
    vec![RelPath::new("src/a.py"), RelPath::new("docs/readme.md")]
}

fn file(ids: &[&str]) -> RuleFile {
    let mut file = RuleFile::parse(&format!("{RULES}{REFUSED}"), Path::new(".")).unwrap();
    file.rules = ids.iter().map(|id| file.rules.iter().find(|rule| rule.id == *id).unwrap().clone()).collect();
    file
}

fn listed(
    ids: &[&str],
    run: &dyn Fn(&Cmd) -> Result<Output, ProcError>,
    on_path: &dyn Fn(&str) -> bool,
    files: Option<&[RelPath]>,
) -> Vec<RuleRun> {
    let host = Host { ports: crate::fake_ports::fake_ports(), run, on_path, raw_chars: &Cell::new(Some(999)), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    run_rules_listed(&file(ids), Ok(Path::new(FOLDER)), &[], &host, &[], Ok(files), Ok(None), &hits_without_settings, &|_, _, _| Ok(Vec::new()))
}

fn ok(code: i32, stdout: &str) -> Result<Output, ProcError> {
    Ok(Output { code: Some(code), stdout: stdout.as_bytes().to_vec(), stderr: Vec::new() })
}

fn no_run(cmd: &Cmd) -> Result<Output, ProcError> {
    panic!("nothing may run: {cmd:?}")
}

fn no_lookup(program: &str) -> bool {
    panic!("nothing may be looked up: {program}")
}

fn ruff_only(program: &str) -> bool {
    program == "ruff"
}

fn flagged(rule: &str) -> RuleRun {
    RuleRun::new(rule.into(), Engine::Ruff, RuleOutcome::Findings(vec![]), None).with_no_files(WHY).with_files(vec![]).with_reads(vec![])
}

fn first_found(raw_chars: Option<usize>) -> RuleRun {
    let mut finding =
        Finding::new("first", (Engine::Ruff, Kind::Quality, Severity::Error), RelPath::new("src/a.py"), 1, Some(4), "none", "f");
    finding.owner = Some("repo".into());
    RuleRun::new("first".into(), Engine::Ruff, RuleOutcome::Findings(vec![finding]), raw_chars)
}

#[test]
fn the_base_reaches_each_rules_run_alone_and_both_passes_of_a_shared_group() {
    let answered = |base: &str| (Some(base.to_string()), true);
    let probe = |base: &str| (Some(base.to_string()), false);
    let cases: [(&[&str], Vec<(Option<String>, bool)>, Vec<Vec<&str>>); 2] = [
        (&["first"], vec![answered("abc123")], vec![vec!["check", "--no-cache", "--output-format", "json", "--ignore-noqa", "--select=E711", "."]]),
        (
            &["first", "third"],
            vec![probe("abc123"), probe("abc123"), answered("abc123"), answered("abc123")],
            vec![vec!["check", "--no-cache", "--output-format", "json", "--ignore-noqa", "--select=E711,E501", "."]],
        ),
    ];
    for (ids, want, want_ran) in cases {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let recorded = Rc::clone(&seen);
        let hits = move |rule: &Rule, _: Result<&Path, &Stop>, host: &Host| {
            let cmd = entry_cmd(entry_of(rule.engine), OsStr::new(&rule.check), &[], None, Path::new(FOLDER), crate::fake_ports::fake_ports());
            let ran = (host.run)(&cmd).is_ok();
            recorded.borrow_mut().push((host.base.map(str::to_string), ran));
            Ok(vec![])
        };
        let ran = RefCell::new(Vec::new());
        let run = |cmd: &Cmd| {
            ran.borrow_mut().push(cmd.args.iter().map(|arg| arg.to_string_lossy().into_owned()).collect::<Vec<_>>());
            ok(0, "[]")
        };
        let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &no_lookup, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: Some("abc123"), only: &[], settings: &[] };
        let got = run_rules_listed(&file(ids), Ok(Path::new(FOLDER)), &[], &host, &[], Ok(None), Ok(None), &hits, &|_, _, _| Ok(Vec::new()));
        assert_eq!(got.len(), ids.len(), "{ids:?}");
        assert_eq!(*seen.borrow(), want, "{ids:?}");
        assert_eq!(ran.into_inner(), want_ran, "{ids:?}");
    }
}

#[test]
fn the_central_settle_runs_before_every_flow() {
    let abs_refused = format!("ast-grep rule {ABS} is an absolute path: a check names a file inside the rule file's folder (override: ast_grep_rule_outside_folder)");
    let cases = [
        ("ruff", Engine::Ruff, "flake8-bugbear", "ruff check `flake8-bugbear`: `flake8-bugbear` is not a rule code, a code prefix or ALL, so cctao cannot tell which findings it selects"),
        ("shellcheck", Engine::ShellCheck, "sc2086", "shellcheck check `sc2086` is not one ShellCheck code such as `SC2086`, so cctao cannot tell which findings it selects"),
        ("clippy", Engine::Clippy, "rustdoc::broken_intra_doc_links", "clippy check `rustdoc::broken_intra_doc_links` is a rustdoc lint: clippy never runs rustdoc lints, so cctao cannot report it"),
        ("ast-grep", Engine::AstGrep, ABS, abs_refused.as_str()),
        ("git", Engine::Git, "other", "git check `other` is not one git counts: the git entry checks only `test_ratio`, `co_change`, `line_refs` and `change_adds`"),
    ];
    for (name, engine, check, stderr) in cases {
        let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"{name}\"\ncheck = \"{check}\"\npaths = [\"src/**\"]\nfix = \"f\"\n");
        let file = RuleFile::parse(&text, Path::new(".")).unwrap();
        let host = Host { ports: crate::fake_ports::fake_ports(), run: &no_run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
        let hits = |_: &Rule, _: Result<&Path, &Stop>, _: &Host| panic!("no flow may run");
        let files = [RelPath::new("src/a.py")];
        let got = run_rules_listed(&file, Ok(Path::new(FOLDER)), &[], &host, &[], Ok(Some(&files)), Ok(None), &hits, &|_, _, _| Ok(Vec::new()));
        let outcome = RuleOutcome::Failed { rule: "r".into(), engine, code: None, stderr: stderr.into(), errors: Vec::new() };
        assert_eq!(got, vec![RuleRun::new("r".into(), engine, outcome, None).with_files(vec![]).with_reads(vec![])], "{name}");
    }
}

#[test]
fn sgconfig_refusal_precedes_no_files_for_every_ast_grep_rule() {
    let folder = if cfg!(windows) { r"C:\engines-zut-sgconfig" } else { "/engines-zut-sgconfig" };
    let why = if cfg!(windows) {
        r"C:\engines-zut-sgconfig\sgconfig.yml declares customLanguages, which can load native code; cctao does not run ast-grep there"
    } else {
        "/engines-zut-sgconfig/sgconfig.yml declares customLanguages, which can load native code; cctao does not run ast-grep there"
    };
    let text = r#"version = 1
[kits.all]
paths = ["**"]
[[rule]]
id = "excluded"
engine = "ast-grep"
check = "names.yml"
fix = "f"
outside_kits = ["all"]
[[rule]]
id = "unmatched"
engine = "ast-grep"
check = "names.yml"
fix = "f"
paths = ["missing/**"]
[[rule]]
id = "outside-only"
engine = "ast-grep"
check = "names.yml"
fix = "f"
paths = ["src/**"]
[[rule]]
id = "matching"
engine = "ast-grep"
check = "names.yml"
fix = "f"
paths = ["docs/**"]
[[rule]]
id = "ruff"
engine = "ruff"
check = "E711"
fix = "f"
paths = ["missing/**"]
"#;
    let file = RuleFile::parse(text, Path::new(folder)).unwrap();
    let fake = ports_fakes::FakeFiles::new().with_file(Path::new(folder).join("sgconfig.yml"), "customLanguages: {}\n");
    let ports = crate::EnginePorts { files: &fake, ..crate::fake_ports::fake_ports() };
    let host = Host { ports, run: &no_run, on_path: &no_lookup, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    let only = [RelPath::new("docs")];
    let listing = files();
    let got = run_rules_listed(&file, Ok(Path::new(folder)), &only, &host, &[], Ok(Some(&listing)), Ok(None), &|_, _, _| Ok(vec![]), &|_, _, _| Ok(vec![]));
    let mut failures = Vec::new();
    for (run, id) in got.iter().zip(["excluded", "unmatched", "outside-only", "matching", "ruff"]) {
        let expected = if id == "ruff" {
            flagged(id)
        } else {
            let outcome = RuleOutcome::Failed { rule: id.into(), engine: Engine::AstGrep, code: None, stderr: why.into(), errors: Vec::new() };
            RuleRun::new(id.into(), Engine::AstGrep, outcome, None).with_files(vec![]).with_reads(vec![])
        };
        if *run != expected {
            failures.push((id, run, expected));
        }
    }
    assert_eq!(got.len(), 5);
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn a_rule_matching_no_file_is_flagged_with_nothing_run_or_looked_up() {
    let files = files();
    let got = listed(&["elsewhere"], &no_run, &no_lookup, Some(&files));
    assert_eq!(got, vec![flagged("elsewhere")]);
    assert_eq!(got[0].no_files.as_deref(), Some("its paths match no file in the rule file's folder"));
    assert_eq!(got[0].files, Some(vec![]));
}

#[test]
fn a_rule_matching_a_file_runs_with_no_flag() {
    let files = files();
    let run = |_: &Cmd| ok(1, E711);
    let checked = vec![RelPath::new("src/a.py")];
    assert_eq!(listed(&["first"], &run, &ruff_only, Some(&files)), vec![first_found(Some(88)).with_files(checked).with_reads(vec![])]);

    let folders = ["a", "b"].map(|stem| format!("src/{}", stem.repeat(17_000)));
    let only = folders.each_ref().map(|dir| RelPath::new(&format!("{dir}/a.py")));
    let listing = [only[0].clone(), RelPath::new(&format!("{}/b.py", folders[0])), only[1].clone()];
    let calls = Cell::new(0);
    let run = |cmd: &Cmd| {
        assert_eq!(cmd.args.first().unwrap(), "check");
        let batch = calls.get();
        assert_eq!(cmd.args.last().unwrap(), OsStr::new(&format!("./{}", folders[batch])));
        calls.set(batch + 1);
        ok(1, &serde_json::json!([{
            "code": "E711", "filename": only[batch].as_str(),
            "location": {"row": 1, "column": 4}, "message": "none"
        }]).to_string())
    };
    let host = Host {
        ports: crate::fake_ports::fake_ports(), run: &run, on_path: &ruff_only,
        raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let got = run_rules_listed(
        &file(&["first"]), Ok(Path::new(FOLDER)), &only, &host, &[], Ok(Some(&listing)), Ok(None),
        &hits_without_settings, &|_, _, _| Ok(vec![]),
    );
    assert_eq!(calls.get(), 2);
    let RuleOutcome::Findings(findings) = &got[0].outcome else { panic!("expected Ruff findings") };
    assert_eq!(findings.iter().map(|finding| &finding.path).collect::<Vec<_>>(), only.each_ref());
    assert_eq!(got[0].files.as_deref(), Some(listing.as_slice()), "run key covers both batches");
}

#[test]
fn no_listing_flags_nothing_and_every_rule_runs() {
    let run = |_: &Cmd| ok(0, "[]");
    let got = listed(&["elsewhere"], &run, &ruff_only, None);
    assert_eq!(got, vec![RuleRun::new("elsewhere".into(), Engine::Ruff, RuleOutcome::Findings(vec![]), Some(2))]);
    assert_eq!(got[0].no_files, None);
    assert_eq!(got[0].files, None);
}

#[test]
fn an_empty_listing_flags_every_rule() {
    let got = listed(&["first", "elsewhere"], &no_run, &no_lookup, Some(&[]));
    assert_eq!(got, vec![flagged("first"), flagged("elsewhere")]);
}

#[test]
fn a_flagged_rule_between_two_sharing_rules_stays_out_of_their_shared_run() {
    let files = files();
    let ran = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        let select = cmd.args.iter().map(|arg| arg.to_string_lossy().into_owned()).find(|arg| arg.starts_with("--select="));
        let select = select.unwrap_or_else(|| panic!("not a check run: {cmd:?}"));
        ran.borrow_mut().push(select.clone());
        match select.as_str() {
            "--select=E711,E501" => ok(1, E711),
            other => panic!("unexpected check run: {other}"),
        }
    };
    let got = listed(&["first", "elsewhere", "third"], &run, &ruff_only, Some(&files));
    let checked = vec![RelPath::new("src/a.py")];
    assert_eq!(got, vec![
        first_found(Some(88)).with_files(checked.clone()).with_reads(vec![]),
        flagged("elsewhere"),
        RuleRun::new("third".into(), Engine::Ruff, RuleOutcome::Findings(vec![]), None).with_files(checked).with_reads(vec![]),
    ]);
    assert_eq!(ran.into_inner(), vec!["--select=E711,E501"]);
}

const REFUSED: &str = r#"[[rule]]
id = "excluded"
engine = "ruff"
check = "E711"
exclude = ["**"]
fix = "f"
[[rule]]
id = "malformed"
engine = "ruff"
check = "flake8-bugbear"
paths = ["lib/**"]
fix = "m"
[[rule]]
id = "unknown-param"
engine = "ruff"
check = "E711"
paths = ["lib/**"]
params = { nope = ["x"] }
fix = "p"
"#;

#[test]
fn a_refused_rule_is_failed_before_the_no_file_flag_with_nothing_run_or_looked_up() {
    let files = files();
    let malformed = "ruff check `flake8-bugbear`: `flake8-bugbear` is not a rule code, a code prefix or ALL, so cctao cannot tell which findings it selects";
    let param =
        "ruff param nope: a ruff rule reads only the `max_complexity`, `ignore`, `per_file_ignores` param";
    let cases: [(&str, Option<&[RelPath]>, &str); 3] = [
        ("malformed", Some(&files), malformed),
        ("unknown-param", Some(&files), param),
        ("malformed", None, malformed),
    ];
    for (id, listing, stderr) in cases {
        let got = listed(&[id], &no_run, &no_lookup, listing);
        let failed = RuleOutcome::Failed { rule: id.into(), engine: Engine::Ruff, code: None, stderr: stderr.into(), errors: Vec::new() };
        assert_eq!(got, vec![RuleRun::new(id.into(), Engine::Ruff, failed, None).with_files(vec![]).with_reads(vec![])], "{id}, listing {listing:?}");
        assert_eq!(got[0].no_files, None, "{id}");
        assert_eq!(got[0].files, Some(vec![]), "{id}");
    }
}

#[test]
fn failed_listing_precedes_listed_no_file_availability_and_run() {
    let git = Stop::Failed { code: Some(128), stderr: "fatal: index file corrupt".into() };
    let failure = |id: &str, code, stderr: &str| {
        let outcome = RuleOutcome::Failed { rule: id.into(), engine: Engine::Ruff, code, stderr: stderr.into(), errors: Vec::new() };
        RuleRun::new(id.into(), Engine::Ruff, outcome, None).with_files(vec![]).with_reads(vec![])
    };
    let rows = [
        ("refusal", "unknown-param", true, failure("unknown-param", None,
            "ruff param nope: a ruff rule reads only the `max_complexity`, `ignore`, `per_file_ignores` param")),
        ("exclude all", "excluded", true, flagged("excluded")),
        ("unmatched paths", "elsewhere", true, failure("elsewhere", Some(128), "fatal: index file corrupt")),
        ("absent", "first", false, failure("first", Some(128), "fatal: index file corrupt")),
        ("available", "first", true, failure("first", Some(128), "fatal: index file corrupt")),
    ];
    let mut failed = Vec::new();
    for (name, id, available, want) in rows {
        let calls = Rc::new(Cell::new(0));
        let count = Rc::clone(&calls);
        let hits = move |rule: &Rule, folder: Result<&Path, &Stop>, host: &Host| {
            count.set(count.get() + 1);
            hits_without_settings(rule, folder, host)
        };
        let host = Host {
            ports: crate::fake_ports::fake_ports(),
            run: &|_| ok(0, "[]"), on_path: &|_| available, raw_chars: &Cell::new(None),
            skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
        };
        let got = run_rules_listed(
            &file(&[id]), Ok(Path::new(FOLDER)), &[], &host, &[], Err(&git), Ok(None), &hits, &|_, _, _| Ok(vec![]),
        );
        if got != [want] || calls.get() != 0 {
            failed.push((name, got, calls.get()));
        } else {
            eprintln!("{name}: passed");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn ruff_reaches_hits_outside_a_repository() {
    let called = Rc::new(Cell::new(false));
    let seen = Rc::clone(&called);
    let host = Host {
        ports: crate::fake_ports::fake_ports(), run: &no_run, on_path: &no_lookup,
        raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    run_rules_listed(
        &file(&["first"]), Ok(Path::new(FOLDER)), &[], &host, &[], Ok(None), Ok(None),
        &move |_, _, _| { seen.set(true); Ok(vec![]) }, &|_, _, _| Ok(vec![]),
    );
    assert!(called.get());
}

#[test]
fn failed_listing_precedes_not_available() {
    let mut failed = Vec::new();
    let missing = Stop::NotOnPath { program: "git".into() };
    let git = Stop::Failed { code: Some(128), stderr: "not a working copy".into() };
    let outside = Stop::Failed { code: None, stderr: "not a working copy".into() };
    let scripts_failed = Stop::Failed { code: Some(128), stderr: "fatal: x".into() };
    let startup = Stop::Failed { code: None, stderr: "git could not be started".into() };
    let paths = [RelPath::new("quote.sh")];
    for (name, engine, check, present, files, scripts, code, stderr) in [
        ("shellcheck absent", Engine::ShellCheck, "SC2086", false, Err(&missing), Ok(None), None, "version control unavailable"),
        ("shellcheck present", Engine::ShellCheck, "SC2086", true, Err(&missing), Ok(None), None, "version control unavailable"),
        ("ruff absent", Engine::Ruff, "E711", false, Err(&missing), Ok(None), None, "version control unavailable"),
        ("git failed", Engine::ShellCheck, "SC2086", false, Err(&git), Ok(None), Some(128), "not a working copy"),
        ("outside without git", Engine::ShellCheck, "SC2086", false, Ok(None), Err(&missing), None, "version control unavailable"),
        ("outside with git", Engine::ShellCheck, "SC2086", false, Ok(None), Err(&outside), None, "not a working copy"),
        ("scripts only", Engine::ShellCheck, "SC2086", false, Ok(Some(&paths[..])), Err(&scripts_failed), Some(128), "fatal: x"),
        ("startup shellcheck", Engine::ShellCheck, "SC2086", false, Err(&startup), Ok(None), None, "git could not be started"),
        ("startup shellcheck present", Engine::ShellCheck, "SC2086", true, Err(&startup), Ok(None), None, "git could not be started"),
        ("startup ruff", Engine::Ruff, "E711", false, Err(&startup), Ok(None), None, "git could not be started"),
    ] {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let engine_name = match engine { Engine::ShellCheck => "shellcheck", Engine::Ruff => "ruff", _ => unreachable!() };
            let text = format!("version = 1\n[[rule]]\nid = 'r'\nengine = '{engine_name}'\ncheck = '{check}'\nfix = 'f'\n");
            let file = RuleFile::parse(&text, Path::new(FOLDER)).unwrap();
            let host = Host {
                ports: crate::fake_ports::fake_ports(),
                run: &no_run, on_path: &|program| present && program == engine_name, raw_chars: &Cell::new(None),
                skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
            };
            let got = run_rules_listed(
                &file, Ok(Path::new(FOLDER)), &[], &host, &[], files, scripts, &hits_without_settings, &|_, _, _| Ok(vec![]),
            );
            assert_eq!(got[0].outcome, RuleOutcome::Failed {
                rule: "r".into(), engine, code, stderr: stderr.into(),
                errors: Vec::new(),
            }, "{name}");
        }));
        if result.is_err() {
            eprintln!("{name}: FAILED");
            failed.push(name);
        } else {
            eprintln!("{name}: passed");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn a_git_rule_without_git_is_not_available() {
    let missing = Stop::NotOnPath { program: "git".into() };
    let text = "version = 1\n[[rule]]\nid = 'g'\nengine = 'git'\ncheck = 'test_ratio'\nfix = 'f'\nparams = { max_ratio = 1.5, floor = 40, test_paths = ['t/**'] }\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\n";
    let file = RuleFile::parse(text, Path::new(FOLDER)).unwrap();
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &no_run, on_path: &|_| false, raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let got = run_rules_listed(
        &file, Ok(Path::new(FOLDER)), &[], &host, &[], Err(&missing), Ok(None), &hits_without_settings, &|_, _, _| Ok(vec![]),
    );
    let outcomes: Vec<&RuleOutcome> = got.iter().map(|run| &run.outcome).collect();
    assert_eq!(outcomes, [
        &RuleOutcome::NotAvailable { rule: "g".into(), engine: Engine::Git, why: "git not found on PATH".into() },
        &RuleOutcome::Failed { rule: "r".into(), engine: Engine::Ruff, code: None, stderr: "version control unavailable".into(), errors: Vec::new() },
    ]);
}

#[test]
fn each_not_available_cause_and_no_cause_on_another_outcome() {
    let cases = [
        ("absent", "ruff", "E711", false, 0, "", "", RuleRun::new(
            "r".into(), Engine::Ruff,
            RuleOutcome::NotAvailable { rule: "r".into(), engine: Engine::Ruff, why: "ruff not found on PATH".into() }, None,
        ).with_cause(NotAvailableCause::EngineNotOnPath).with_files(vec![]).with_reads(vec![])),
        ("clippy absent", "clippy", "clippy::bool_comparison", false, 0, "", "", RuleRun::new(
            "r".into(), Engine::Clippy,
            RuleOutcome::NotAvailable { rule: "r".into(), engine: Engine::Clippy, why: "cargo-clippy not found on PATH".into() }, None,
        ).with_cause(NotAvailableCause::EngineNotOnPath).with_files(vec![]).with_reads(vec![])),
        ("unknown", "ruff", "ZZZ999", true, 2, "", "ruff failed\n  Cause: Unknown rule selector `ZZZ999` in `select` from the CLI\n", RuleRun::new(
            "r".into(), Engine::Ruff,
            RuleOutcome::NotAvailable { rule: "r".into(), engine: Engine::Ruff, why: "ruff (version unknown) does not know the check `ZZZ999`: Cause: Unknown rule selector `ZZZ999` in `select` from the CLI".into() }, Some(77),
        ).with_cause(NotAvailableCause::UnknownCheck).with_files(vec![]).with_reads(vec![])),
        ("Tessera", "ting", "slop", false, 0, "", "", RuleRun::new(
            "r".into(), Engine::Tessera,
            RuleOutcome::NotAvailable { rule: "r".into(), engine: Engine::Tessera, why: format!("no adapter for {} in this build", Engine::Tessera.name()) }, None,
        ).with_cause(NotAvailableCause::Other).with_files(vec![]).with_reads(vec![])),
        ("clean", "ruff", "E711", true, 0, "[]", "", RuleRun::new(
            "r".into(), Engine::Ruff, RuleOutcome::Findings(vec![]), Some(2),
        )),
    ];
    for (name, engine, check, present, code, stdout, stderr, expected) in cases {
        let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"{engine}\"\ncheck = \"{check}\"\nfix = \"f\"\n");
        let file = RuleFile::parse(&text, Path::new(".")).unwrap();
        let run = |cmd: &Cmd| {
            assert!(present && engine == "ruff", "unexpected run in {name}: {cmd:?}");
            Ok(Output { code: Some(code), stdout: stdout.as_bytes().to_vec(), stderr: stderr.as_bytes().to_vec() })
        };
        let on_path = |program: &str| present && program == "ruff";
        let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &on_path, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
        let got = run_rules_listed(&file, Ok(Path::new(FOLDER)), &[], &host, &[], Ok(None), Ok(None), &hits_without_settings, &|_, _, _| Ok(Vec::new()));
        assert_eq!(got, vec![expected], "{name}");
    }
}

#[test]
fn skipped_files_are_scoped_to_each_single_rule_run() {
    let mut file = file(&["first", "third"]);
    for (rule, check) in file.rules.iter_mut().zip(["SC2086", "SC2046"]) {
        rule.engine = Engine::ShellCheck;
        rule.check = check.into();
    }
    let entry = |path: &str| crate::Skipped {
        rule: "first".into(), engine: Engine::ShellCheck, path: RelPath::new(path), why: "SC1009".into(),
    };
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &no_run, on_path: &no_lookup, raw_chars: &Cell::new(None),
        skipped: &Cell::new(vec![entry("src/stale.sh")]), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let hits = move |rule: &Rule, _: Result<&Path, &Stop>, host: &Host| {
        let mut skipped = host.skipped.take();
        if rule.id == "first" {
            skipped.extend([entry("src/a.sh"), entry("src/b.sh"), entry("lib/c.sh")]);
        }
        host.skipped.set(skipped);
        Ok(vec![])
    };
    let only = [RelPath::new("src/a.sh"), RelPath::new("lib"), RelPath::new("src/stale.sh")];
    let got = run_rules_listed(&file, Ok(Path::new(FOLDER)), &only, &host, &[], Ok(None), Ok(None), &hits, &|_, _, _| Ok(Vec::new()));
    assert_eq!(got[0].skipped, vec![entry("src/a.sh")]);
    assert!(got[1].skipped.is_empty());
}

#[test]
fn outside_kit_excluding_every_path_never_runs_clippy() {
    let text = "version = 1\n[kits.all]\npaths = [\"**\"]\n[[rule]]\nid = \"r\"\nengine = \"clippy\"\ncheck = \"clippy::bool_comparison\"\nfix = \"f\"\noutside_kits = [\"all\"]\n";
    let file = RuleFile::parse(text, Path::new(".")).unwrap();
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &no_run, on_path: &no_lookup, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    let got = run_rules_listed(&file, Ok(Path::new(FOLDER)), &[], &host, &[], Ok(None), Ok(None), &hits_without_settings, &|_, _, _| Ok(Vec::new()));
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].no_files.as_deref(), Some("its paths match no file in the rule file's folder"));
    assert_eq!(got[0].outcome, RuleOutcome::Findings(vec![]));
}

#[test]
fn base_contract_run_rules_listed() {
    let text = "version = 1\n[[rule]]\nid = \"r\"\nengine = \"ruff\"\ncheck = \"E711\"\nfix = \"f\"\nonly_with_base = true\n";
    let file = RuleFile::parse(text, Path::new(".")).unwrap();
    let seen = RefCell::new(Vec::new());
    let on_path = |program: &str| {
        seen.borrow_mut().push(format!("lookup {program}"));
        true
    };
    let run = |cmd: &Cmd| {
        seen.borrow_mut().push(format!("run {}", cmd.program.to_string_lossy()));
        ok(0, "[]")
    };
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &on_path, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    let got = run_rules_listed(&file, Ok(Path::new(FOLDER)), &[], &host, &[], Ok(None), Ok(None), &hits_without_settings, &|_, _, _| Ok(Vec::new()));
    let expected = RuleRun::new(
        "r".into(), Engine::Ruff,
        RuleOutcome::NotAvailable {
            rule: "r".into(), engine: Engine::Ruff,
            why: "reports only what a change adds; run with --base".into(),
        }, None,
    ).with_cause(NotAvailableCause::Other).with_files(vec![]).with_reads(vec![]);
    assert_eq!(got, vec![expected]);
    assert_eq!(*seen.borrow(), Vec::<String>::new());
}

#[test]
fn a_bad_count_param_with_ast_grep_absent_is_failed_not_not_available() {
    let text = "version = 1\n[[rule]]\nid = \"r\"\nengine = \"ast-grep\"\ncheck = \"names.yml\"\npaths = [\"src/**\"]\nparams = { count = \"wrong\" }\nfix = \"f\"\n";
    let file = RuleFile::parse(text, Path::new(".")).unwrap();
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &no_run, on_path: &|_| false, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: Some("abc123"), only: &[], settings: &[] };
    let stderr = "param count in names.yml: takes only \"setup-vs-tests\"";
    let failed = RuleOutcome::Failed { rule: "r".into(), engine: Engine::AstGrep, code: None, stderr: stderr.into(), errors: Vec::new() };
    let listings: [Option<&[RelPath]>; 2] = [None, Some(&[])];
    for listing in listings {
        let got = run_rules_listed(
            &file, Ok(Path::new(FOLDER)), &[], &host, &[], Ok(listing), Ok(None), &hits_without_settings, &|_, _, _| Ok(Vec::new()),
        );
        assert_eq!(got, vec![RuleRun::new("r".into(), Engine::AstGrep, failed.clone(), None).with_files(vec![]).with_reads(vec![])], "listing {listing:?}");
    }
}

#[test]
fn a_check_climbing_above_the_folder_with_ast_grep_absent_is_failed_not_not_available() {
    let text = "version = 1\n[[rule]]\nid = \"r\"\nengine = \"ast-grep\"\ncheck = \"../x.yml\"\npaths = [\"src/**\"]\nfix = \"f\"\n";
    let file = RuleFile::parse(text, Path::new(".")).unwrap();
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &no_run, on_path: &|_| false, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    let stderr = "ast-grep rule ../x.yml is outside the rule file's folder (override: ast_grep_rule_outside_folder)";
    let failed = RuleOutcome::Failed { rule: "r".into(), engine: Engine::AstGrep, code: None, stderr: stderr.into(), errors: Vec::new() };
    let listings: [Option<&[RelPath]>; 2] = [None, Some(&[])];
    for listing in listings {
        let got = run_rules_listed(
            &file, Ok(Path::new(FOLDER)), &[], &host, &[], Ok(listing), Ok(None), &hits_without_settings, &|_, _, _| Ok(Vec::new()),
        );
        assert_eq!(got, vec![RuleRun::new("r".into(), Engine::AstGrep, failed.clone(), None).with_files(vec![]).with_reads(vec![])], "listing {listing:?}");
        assert_eq!(got[0].no_files, None, "listing {listing:?}");
    }
    let mut allowed = file;
    allowed.refusal_overrides = vec![rules::RuleSetting::AstGrepRuleOutsideFolder];
    let seen = Cell::new(Vec::new());
    let got = run_rules_listed(
        &allowed, Ok(Path::new(FOLDER)), &[], &host, &[], Ok(None), Ok(None),
        &|rule, folder, host| {
            seen.set(host.settings.to_vec());
            hits_without_settings(rule, folder, host)
        },
        &|_, _, _| Ok(Vec::new()),
    );
    assert_eq!(seen.take(), [rules::RuleSetting::AstGrepRuleOutsideFolder]);
    assert!(matches!(got[0].outcome, RuleOutcome::NotAvailable { .. }));
}

#[test]
fn the_carrier_of_a_shared_group_carries_the_union_and_the_others_their_own_files() {
    let text = "version = 1\n[[rule]]\nid = \"src\"\nengine = \"ruff\"\ncheck = \"E711\"\npaths = [\"src/**\"]\nfix = \"f\"\n\
                [[rule]]\nid = \"lib\"\nengine = \"ruff\"\ncheck = \"E501\"\npaths = [\"lib/**\", \"src/a.py\"]\nfix = \"g\"\n";
    let file = RuleFile::parse(text, Path::new(".")).unwrap();
    let ran = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        ran.borrow_mut().push(cmd.args.iter().map(|arg| arg.to_string_lossy().into_owned()).collect::<Vec<_>>());
        ok(0, "[]")
    };
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &ruff_only, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    let files = [
        RelPath::new("src/a.py"),
        RelPath::new("src/z.py"),
        RelPath::new("lib/c.py"),
        RelPath::new("lib/b.py"),
        RelPath::new("docs/readme.md"),
    ];
    let got = run_rules_listed(
        &file, Ok(Path::new(FOLDER)), &[], &host, &[], Ok(Some(&files)), Ok(None), &hits_without_settings,
        &|rule, _, _| Ok(vec![RelPath::new(&rule.id), RelPath::new("shared.toml")]),
    );
    assert_eq!(got[0].reads, Some(vec![RelPath::new("lib"), RelPath::new("shared.toml"), RelPath::new("src")]));
    assert_eq!(got[1].reads, Some(vec![RelPath::new("lib"), RelPath::new("shared.toml")]));
    assert_eq!(
        ran.into_inner(),
        vec![vec!["check", "--no-cache", "--output-format", "json", "--ignore-noqa", "--isolated", "--select=E711,E501", "."]]
    );
    let files: Vec<(Option<usize>, Option<Vec<RelPath>>)> = got.iter().map(|run| (run.raw_chars, run.files.clone())).collect();
    assert_eq!(files, vec![
        (Some(2), Some(vec![RelPath::new("lib/b.py"), RelPath::new("lib/c.py"), RelPath::new("src/a.py"), RelPath::new("src/z.py")])),
        (None, Some(vec![RelPath::new("lib/b.py"), RelPath::new("lib/c.py"), RelPath::new("src/a.py")])),
    ]);
}

#[test]
fn a_rule_with_no_file_under_only_is_settled_with_the_why_and_runs_nothing() {
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &no_run, on_path: &no_lookup, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    let hits = |_: &Rule, _: Result<&Path, &Stop>, _: &Host| panic!("no flow may run");
    let files = files();
    let under = |rule: &str| {
        RuleRun::new(rule.into(), Engine::Ruff, RuleOutcome::Findings(vec![]), None)
            .with_no_files("no file of the rule under the paths given")
            .with_files(vec![]).with_reads(vec![])
    };
    let cases: [(&str, &[&str], &[&str], Vec<RuleRun>); 4] = [
        ("an own rule, nothing under the folder given", &["first", "third"], &["docs"], vec![under("first"), under("third")]),
        ("a path no listed file lies under", &["first"], &["src/gone.py"], vec![under("first")]),
        ("a look-alike folder", &["first"], &["sr"], vec![under("first")]),
        ("paths matching no file at all keep their why", &["elsewhere"], &["docs"], vec![flagged("elsewhere")]),
    ];
    for (label, ids, only, expected) in cases {
        let only: Vec<RelPath> = only.iter().map(|path| RelPath::new(path)).collect();
        let got = run_rules_listed(&file(ids), Ok(Path::new(FOLDER)), &only, &host, &[], Ok(Some(&files)), Ok(None), &hits, &|_, _, _| Ok(Vec::new()));
        assert_eq!(got, expected, "{label}");
        assert_eq!(got[0].raw_chars, None, "{label}");
    }
    let text = "version = 1\n[[rule]]\nid = 'shell'\nengine = 'shellcheck'\ncheck = 'SC2086'\nfix = 'f'\n";
    let shell = RuleFile::parse(text, Path::new(".")).unwrap();
    let listed = [RelPath::new("README.md"), RelPath::new("bin/deploy")];
    let got = run_rules_listed(
        &shell, Ok(Path::new(FOLDER)), &listed[..1], &host, &[], Ok(Some(&listed)), Ok(Some(&listed[1..])), &hits,
        &|_, _, _| Ok(Vec::new()),
    );
    let expected = RuleRun::new("shell".into(), Engine::ShellCheck, RuleOutcome::Findings(vec![]), None)
        .with_no_files(rules::NO_FILE_UNDER_PATHS_WHY)
        .with_files(vec![])
        .with_reads(vec![]);
    assert_eq!(got, vec![expected], "Markdown excludes the only listed script");
    let run = |_: &Cmd| ok(1, E711);
    let only = [RelPath::new("src")];
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &ruff_only, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    let got = run_rules_listed(
        &file(&["first"]), Ok(Path::new(FOLDER)), &only, &host, &[], Ok(Some(&files)), Ok(None), &hits_without_settings,
        &|_, _, _| Ok(Vec::new()),
    );
    assert_eq!(got, vec![first_found(Some(88)).with_files(vec![RelPath::new("src/a.py")]).with_reads(vec![])], "a file under only runs");
}

#[test]
fn an_apart_rule_runs_alone_over_the_folder_while_the_others_get_the_paths() {
    let text = format!("{RULES}[[rule]]\nid = \"dup\"\nengine = \"pylint\"\ncheck = \"R0801\"\nfix = \"d\"\n");
    let mut file = RuleFile::parse(&text, Path::new(".")).unwrap();
    file.rules = ["first", "dup", "third"].iter().map(|id| file.rules.iter().find(|rule| rule.id == *id).unwrap().clone()).collect();
    let files = [RelPath::new("src/a.py"), RelPath::new("docs/b.py")];
    let only = [RelPath::new("src/a.py"), RelPath::new("src/gone.py")];
    let seen = Rc::new(RefCell::new(Vec::new()));
    let recorded = Rc::clone(&seen);
    let hits = move |rule: &Rule, _: Result<&Path, &Stop>, host: &Host| {
        let cmd = entry_cmd(entry_of(rule.engine), OsStr::new(&rule.check), &[], None, Path::new(FOLDER), crate::fake_ports::fake_ports());
        let _ = (host.run)(&cmd);
        recorded.borrow_mut().push((rule.id.clone(), host.only.iter().map(|path| path.as_str().to_string()).collect::<Vec<_>>()));
        let hit = |path: &str| Hit { path: RelPath::new(path), line: Some(1), col: None, what: "dup".into() };
        Ok(if rule.id == "dup" { vec![hit("docs/b.py"), hit("src/a.py")] } else { vec![] })
    };
    let run = |_: &Cmd| ok(0, "[]");
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    let reads = |rule: &Rule, _: &Path, _: &[RelPath]| -> Result<Vec<RelPath>, String> {
        if rule.id == "dup" {
            return Ok(vec![RelPath::new("cfg.toml")]);
        }
        Ok(vec![RelPath::new(&rule.id), RelPath::new("shared.toml")])
    };
    let got = run_rules_listed(&file, Ok(Path::new(FOLDER)), &only, &host, &[], Ok(Some(&files)), Ok(None), &hits, &reads);
    assert_eq!(got[0].raw_chars, None);
    assert_eq!(got[0].reads, Some(vec![RelPath::new("first"), RelPath::new("shared.toml")]));
    assert_eq!(got[1].reads, Some(vec![RelPath::new("cfg.toml")]));
    assert_eq!(got[2].reads, Some(vec![RelPath::new("shared.toml"), RelPath::new("third")]));
    let given = || vec!["src/a.py".to_string()];
    assert_eq!(*seen.borrow(), vec![
        ("first".to_string(), given()),
        ("third".to_string(), given()),
        ("first".to_string(), given()),
        ("third".to_string(), given()),
        ("dup".to_string(), vec![]),
    ]);
    let RuleOutcome::Findings(found) = &got[1].outcome else { panic!("dup: {:?}", got[1]) };
    assert_eq!(found.iter().map(|finding| finding.path.as_str()).collect::<Vec<_>>(), vec!["src/a.py"]);
    assert_eq!(got[1].files, Some(vec![RelPath::new("docs/b.py"), RelPath::new("src/a.py")]), "dup checked the folder");
}

#[test]
fn reads_are_collected_only_for_a_run_with_known_files() {
    let listing = files();
    let rows = [
        ("malformed", true, Some(listing.as_slice()), Some(vec![])),
        ("elsewhere", true, Some(listing.as_slice()), Some(vec![])),
        ("first", false, Some(listing.as_slice()), Some(vec![])),
        ("first", true, None, None),
        ("first", true, Some(listing.as_slice()), Some(vec![RelPath::new("cfg.toml")])),
    ];
    for (id, available, files, want) in rows {
        let host = Host { ports: crate::fake_ports::fake_ports(), run: &|_| ok(0, "[]"), on_path: &|_| available, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
        let runs = run_rules_listed(
            &file(&[id]), Ok(Path::new(FOLDER)), &[], &host, &[], Ok(files), Ok(None),
            &|rule, folder, host| crate::engine_hits::engine_hits(rule, folder, host, &[]),
            &|_, folder, checked| {
                assert_eq!(folder, Path::new(FOLDER));
                assert_eq!(checked, &[RelPath::new("src/a.py")]);
                Ok(vec![RelPath::new("cfg.toml"), RelPath::new("cfg.toml")])
            },
        );
        assert_eq!(runs[0].reads, want, "{id}, available={available}, files={files:?}");
    }
}

#[test]
fn a_run_takes_its_reads_list_or_fails_with_its_why() {
    let listing = files();
    let folder = Ok(Path::new(FOLDER));
    let no_folder = Stop::Failed { code: None, stderr: "no folder".into() };
    let found = Ok(vec![Hit { path: RelPath::new("src/a.py"), line: Some(1), col: Some(4), what: "none".into() }]);
    let cfg = Ok(vec![RelPath::new("cfg.toml")]);
    let why = "cfg.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file";
    let unreadable = RuleOutcome::Failed {
        rule: "first".into(), engine: Engine::Ruff, code: None, stderr: why.into(), errors: Vec::new(),
    };
    let absent = RuleOutcome::NotAvailable { rule: "first".into(), engine: Engine::Ruff, why: "ruff not found on PATH".into() };
    let rows: [(&str, &str, Result<&Path, &Stop>, Result<Vec<Hit>, Stop>, Result<Vec<RelPath>, String>, RuleRun, usize); 7] = [
        ("reads listed", "first", folder, found.clone(), cfg.clone(),
            first_found(Some(88)).with_files(vec![RelPath::new("src/a.py")]).with_reads(vec![RelPath::new("cfg.toml")]), 1),
        ("reads refused", "first", folder, found.clone(), Err(why.into()),
            RuleRun::new("first".into(), Engine::Ruff, unreadable.clone(), Some(88)).with_files(vec![RelPath::new("src/a.py")]), 1),
        ("reads refused after a skip", "first", folder, found.clone(), Err(why.into()),
            RuleRun::new("first".into(), Engine::Ruff, unreadable, Some(88)).with_skipped(vec![crate::Skipped {
                rule: "first".into(), engine: Engine::Ruff, path: RelPath::new("src/b.py"), why: "not parsed".into(),
            }]).with_files(vec![RelPath::new("src/a.py")]), 1),
        ("not available", "first", folder, Err(Stop::NotOnPath { program: "ruff".into() }), cfg.clone(),
            RuleRun::new("first".into(), Engine::Ruff, absent, Some(88)).with_cause(NotAvailableCause::EngineNotOnPath)
                .with_files(vec![]).with_reads(vec![]), 0),
        ("no files", "first", folder, Err(Stop::NoFiles { why: "no Python sources".into() }), cfg.clone(),
            RuleRun::new("first".into(), Engine::Ruff, RuleOutcome::Findings(vec![]), Some(88)).with_no_files("no Python sources")
                .with_files(vec![]).with_reads(vec![]), 0),
        ("no folder", "first", Err(&no_folder), found.clone(), cfg.clone(),
            first_found(Some(88)).with_files(vec![]).with_reads(vec![]), 0),
        ("settled before the run", "elsewhere", folder, found, cfg, flagged("elsewhere"), 0),
    ];
    for (name, id, folder, got, listed, want, want_calls) in rows {
        let calls = Cell::new(0);
        let host = Host {
            ports: crate::fake_ports::fake_ports(), run: &no_run, on_path: &no_lookup,
            raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
        };
        let hits = |_: &Rule, _: Result<&Path, &Stop>, host: &Host| {
            host.raw_chars.set(Some(88));
            if name == "reads refused after a skip" {
                host.skipped.set(vec![crate::Skipped {
                    rule: "first".into(), engine: Engine::Ruff, path: RelPath::new("src/b.py"), why: "not parsed".into(),
                }]);
            }
            got.clone()
        };
        let reads = |_: &Rule, _: &Path, _: &[RelPath]| {
            calls.set(calls.get() + 1);
            listed.clone()
        };
        let runs = run_rules_listed(
            &file(&[id]), folder, &[], &host, &[], Ok(Some(&listing)), Ok(None), &hits, &reads,
        );
        assert_eq!(runs, [want], "{name}");
        assert_eq!(calls.get(), want_calls, "{name}");
    }
}
