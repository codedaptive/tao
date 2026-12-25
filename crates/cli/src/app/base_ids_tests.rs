// codechi:test zut
//! ZUT for base_ids.rs: which head runs the comparison runs again on the base, from literal runs.

use super::base_ids::base_ids;
use engines::RuleRun;
use rules::{Engine, Finding, Kind, RelPath, Rule, RuleFile, RuleOutcome, Severity};
use std::path::PathBuf;

/// A rule file with `q` (ruff), `e` (ast-grep), `g` (git) and `c` (ast-grep in count mode, a change rule).
fn rules() -> RuleFile {
    let mut count = Rule::new("c", Engine::AstGrep, "setup-vs-tests.yml");
    count.params.insert("count".into(), "setup-vs-tests".into());
    let mut rf = RuleFile::new(PathBuf::from("/repo"));
    rf.rules = vec![
        Rule::new("q", Engine::Ruff, "F401"),
        Rule::new("e", Engine::AstGrep, "no-eval"),
        Rule::new("g", Engine::Git, "no-large-files"),
        count,
    ];
    rf
}

fn finding(rule: &str, engine: Engine) -> Finding {
    Finding::new(rule, (engine, Kind::Quality, Severity::Error), RelPath::new("a.py"), 1, None, "found", "Fix it.")
}

fn found(rule: &str, engine: Engine) -> RuleRun {
    RuleRun::new(rule.to_string(), engine, RuleOutcome::Findings(vec![finding(rule, engine)]), None)
}

fn run(rule: &str, engine: Engine, outcome: RuleOutcome) -> RuleRun {
    RuleRun::new(rule.to_string(), engine, outcome, None)
}

#[test]
fn base_ids_are_the_runs_with_findings_but_the_change_rules_in_run_order() {
    let failed = RuleOutcome::Failed {
        rule: "q".into(),
        engine: Engine::Ruff,
        code: Some(2),
        stderr: "boom".into(),
        errors: Vec::new(),
    };
    let absent = RuleOutcome::NotAvailable { rule: "q".into(), engine: Engine::Ruff, why: "not on PATH".into() };
    let rows: Vec<(&str, Vec<RuleRun>, Vec<&str>)> = vec![
        ("a run with a finding", vec![found("q", Engine::Ruff)], vec!["q"]),
        ("a run with no finding", vec![run("q", Engine::Ruff, RuleOutcome::Findings(vec![]))], vec![]),
        ("a failed run", vec![run("q", Engine::Ruff, failed)], vec![]),
        ("a run not available", vec![run("q", Engine::Ruff, absent)], vec![]),
        ("a git run", vec![found("g", Engine::Git)], vec![]),
        ("an ast-grep count-mode run", vec![found("c", Engine::AstGrep)], vec![]),
        (
            "run order, not rule-file order",
            vec![found("e", Engine::AstGrep), found("g", Engine::Git), found("c", Engine::AstGrep), found("q", Engine::Ruff)],
            vec!["e", "q"],
        ),
        ("no runs", vec![], vec![]),
    ];
    for (name, runs, expected) in rows {
        assert_eq!(base_ids(&rules(), &runs), expected, "{name}");
    }
}
