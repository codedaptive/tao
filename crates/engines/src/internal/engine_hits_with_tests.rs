// codechi:test zut
//! ZUT for engine_hits_with: ShellCheck's script scope settles first, then a base-marked rule's missing base, both
//! before availability; then the probed version's tested lines, then the list floor.
//! The base-present, no-script, and unmarked rows are regression guards; the off-path row guards that the missing base
//! settles before the PATH lookup. An ESLint rule with no node on PATH stops naming node, and nothing runs.

use crate::engine_hits_with::engine_hits_with;
use crate::host::Host;
use crate::types::{EngineVersion, Stop};
use procio::{Cmd, Output};
use rules::RuleFile;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

#[test]
fn base_contract_engine_hits() {
    let cases = [
        ("base present", "swiftlint", "force_cast", "only_with_base = true", Some("abc123"), true,
            Ok(vec![]), vec!["lookup swiftlint", "run swiftlint"]),
        ("no script", "shellcheck", "SC2086", "only_with_base = true", None, true, Err(Stop::NoFiles { why: "no file its engine checks".into() }), vec![]),
        ("unmarked", "swiftlint", "force_cast", "", None, true,
            Ok(vec![]), vec!["lookup swiftlint", "run swiftlint"]),
        ("base missing", "ruff", "E711", "only_with_base = true", None, true, Err(Stop::NotAvailable { why: "reports only what a change adds; run with --base".into() }), vec![]),
        ("base missing, off path", "ruff", "E711", "only_with_base = true", None, false, Err(Stop::NotAvailable { why: "reports only what a change adds; run with --base".into() }), vec![]),
    ];
    let mut wrong = Vec::new();
    for (name, engine, check, mark, base, found, expected, calls) in cases {
        let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"{engine}\"\ncheck = \"{check}\"\nfix = \"f\"\n{mark}\n");
        let folder = Path::new(crate::fake_top::FAKE_TOP);
        let repo = crate::fake_copy::fake_copy(&["A.swift"]);
        let files = ports_fakes::FakeFiles::new().with_folder(folder).with_file(folder.join("A.swift"), "");
        let ports = crate::EnginePorts { repo: &repo, files: &files, ..crate::fake_ports::fake_ports() };
        let rule = RuleFile::parse(&text, folder).unwrap().rules.remove(0);
        let seen = RefCell::new(Vec::new());
        let on_path = |program: &str| {
            seen.borrow_mut().push(format!("lookup {program}"));
            found
        };
        let run = |cmd: &Cmd| {
            seen.borrow_mut().push(format!("run {}", cmd.program.to_string_lossy()));
            Ok(Output { code: Some(0), stdout: b"[]".to_vec(), stderr: vec![] })
        };
        let host = Host {
            ports, run: &run, on_path: &on_path, raw_chars: &Cell::new(None),
            skipped: &Default::default(), uncertain: &Default::default(), base, only: &[], settings: &[],
        };
        let got = engine_hits_with(&rule, Ok(folder), &host, &[], &|_| Ok(vec![]));
        let seen = seen.into_inner();
        if got != expected || seen != calls {
            wrong.push(format!("{name}: got {got:?} after {seen:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn scripts_settle_before_shellcheck_availability_and_other_engines_skip_the_lister() {
    let cases = [
        ("empty", "shellcheck", "SC2086", "", Some(vec![]), false, "no file its engine checks"),
        ("outside", "shellcheck", "SC2086", "paths = [\"src/**\"]", Some(vec!["docs/x.sh"]), false, "no file its engine checks"),
        ("absent shellcheck", "shellcheck", "SC2086", "", Some(vec!["src/a.sh"]), true, "shellcheck"),
        ("absent ruff", "ruff", "E711", "", None, true, "ruff"),
    ];
    for (name, engine, check, scope, scripts, lookup, why) in cases {
        let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"{engine}\"\ncheck = \"{check}\"\nfix = \"f\"\n{scope}\n");
        let rule = RuleFile::parse(&text, Path::new(".")).unwrap().rules.remove(0);
        let on_path = |program: &str| {
            assert!(lookup, "{name}: unexpected lookup of {program}");
            assert_eq!(program, engine, "{name}");
            false
        };
        let run = |cmd: &Cmd| panic!("{name}: nothing may run: {cmd:?}");
        let host = Host {
            ports: crate::fake_ports::fake_ports(),
            run: &run, on_path: &on_path, raw_chars: &Cell::new(None),
            skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
        };
        let list = |_: &Path| Ok(scripts.as_ref().expect("lister must not run").iter().map(|path| PathBuf::from(*path)).collect());
        let want = if lookup {
            Stop::NotOnPath { program: why.into() }
        } else {
            Stop::NoFiles { why: why.into() }
        };
        assert_eq!(engine_hits_with(&rule, Ok(Path::new(".")), &host, &[], &list), Err(want), "{name}");
    }
}

#[test]
fn eslint_without_node_is_not_on_path_naming_node() {
    let text = "version = 1\n[[rule]]\nid = \"r\"\nengine = \"eslint\"\ncheck = \"no-var\"\nfix = \"f\"\n";
    let rule = RuleFile::parse(text, Path::new(".")).unwrap().rules.remove(0);
    let run = |cmd: &Cmd| panic!("nothing may run: {cmd:?}");
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &run, on_path: &|program| program != "node", raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let unresolved = Stop::NotAvailable { why: "folder not resolved".into() };
    let got = engine_hits_with(&rule, Err(&unresolved), &host, &[], &|_| Ok(vec![]));
    assert_eq!(got, Err(Stop::NotOnPath { program: "node".into() }));
}

#[test]
fn a_probed_version_settles_after_no_file_base_and_lookup() {
    let missing = Stop::NotAvailable { why: "shellcheck 0.6.0 lacks -f json1, which cctao uses for this rule; install shellcheck 0.7.0 or later".into() };
    let cases = [
        ("missing json1", "shellcheck", "SC2086", Some("0.6.0"), vec!["src/a.sh"], "", Some("abc123"), true, missing, vec!["shellcheck"]),
        ("no files", "shellcheck", "SC2086", Some("0.6.0"), vec![], "", Some("abc123"), true, Stop::NoFiles { why: "no file its engine checks".into() }, vec![]),
        ("missing base", "shellcheck", "SC2086", Some("0.6.0"), vec!["src/a.sh"], "only_with_base = true", None, true, Stop::NotAvailable { why: "reports only what a change adds; run with --base".into() }, vec![]),
        ("tested, not on PATH", "shellcheck", "SC2086", Some("0.11.0"), vec!["src/a.sh"], "", Some("abc123"), false, Stop::NotOnPath { program: "shellcheck".into() }, vec!["shellcheck"]),
        ("untested, not on PATH", "ruff", "E711", Some("0.16.0"), vec![], "", None, false, Stop::NotOnPath { program: "ruff".into() }, vec!["ruff"]),
    ];
    let mut wrong = Vec::new();
    for (name, engine, check, version, scripts, mark, base, found, expected, lookups) in cases {
        let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"{engine}\"\ncheck = \"{check}\"\npaths = [\"src/**\"]\nfix = \"f\"\n{mark}\n");
        let rule = RuleFile::parse(&text, Path::new(".")).unwrap().rules.remove(0);
        let versions = [EngineVersion { engine: rule.engine, version: version.map(str::to_string) }];
        let seen = RefCell::new(Vec::new());
        let on_path = |program: &str| { seen.borrow_mut().push(program.to_string()); found };
        let run = |cmd: &Cmd| panic!("{name}: nothing may run: {cmd:?}");
        let host = Host {
            ports: crate::fake_ports::fake_ports(),
            run: &run, on_path: &on_path, raw_chars: &Cell::new(None),
            skipped: &Default::default(), uncertain: &Default::default(), base, only: &[], settings: &[],
        };
        let list = |_: &Path| Ok(scripts.iter().map(|path| PathBuf::from(*path)).collect());
        let got = engine_hits_with(&rule, Ok(Path::new("/no/such/engines-zut-folder")), &host, &versions, &list);
        let seen = seen.into_inner();
        if got != Err(expected.clone()) || seen != lookups {
            wrong.push(format!("{name}: got {got:?} after {seen:?}; expected {expected:?} after {lookups:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
