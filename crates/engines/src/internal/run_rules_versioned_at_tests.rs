// codechi:test zut

use crate::{run_rules_versioned_at, CheckedRules, EngineVersion, NotAvailableCause, RuleRun};
use rules::{Engine, RuleFile, RuleOutcome};
use std::path::Path;

const RULES: &str = r#"version = 1
owner = "repo"
[[rule]]
id = "slop"
engine = "ting"
check = "slop"
fix = "f"
"#;

#[test]
fn no_base_and_a_base_give_the_same_check_on_rules_that_do_not_read_the_base() {
    let file = RuleFile::parse(RULES, Path::new("engines-zut-no-such-folder")).unwrap();
    let repo = Path::new("/engines-zut-run-rules-versioned-at");
    let not_available = |rule: &str, engine, why: &str| RuleRun {
        rule: rule.to_string(),
        engine,
        outcome: RuleOutcome::NotAvailable { rule: rule.to_string(), engine, why: why.to_string() },
        raw_chars: None,
        no_files: None,
        not_available_cause: Some(NotAvailableCause::Other),
        files: Some(vec![]),
        skipped: Vec::new(),
        uncertain: Vec::new(),
        reads: Some(vec![]),
    };
    let want = CheckedRules {
        runs: vec![
            not_available("slop", Engine::Tessera, &format!("no adapter for {} in this build", Engine::Tessera.name())),
        ],
        engines: vec![
            EngineVersion { engine: Engine::Tessera, version: None },
        ],
    };
    for base in [None, Some("abc123")] {
        assert_eq!(run_rules_versioned_at(&file, repo, &[], base, crate::fake_ports::fake_ports()), want, "base {base:?}");
    }
}

#[test]
fn folder_failure_has_empty_files_and_reads() {
    let top = Path::new(crate::fake_top::FAKE_TOP);
    let env = ports::PathEnv { path: Some(top.into()), pathext: None };
    let processes = ports_fakes::FakeProcesses::new()
        .with_program(top.join(if cfg!(windows) { "ruff.exe" } else { "ruff" }), |_| unreachable!());
    let ports = crate::EnginePorts { processes: &processes, env: &env, ..crate::fake_ports::fake_ports() };
    let file = RuleFile::parse("version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\n", Path::new("missing")).unwrap();
    let checked = run_rules_versioned_at(&file, top, &[], None, ports);
    let run = &checked.runs[0];
    assert!(matches!(&run.outcome, RuleOutcome::Failed { code: None, stderr, .. } if stderr.contains("missing")), "{run:?}");
    assert_eq!(run.files, Some(vec![]));
    assert_eq!(run.reads, Some(vec![]));
}
