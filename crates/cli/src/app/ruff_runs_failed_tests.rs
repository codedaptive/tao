// codechi:test zut
//! ZUT for ruff_runs_failed.rs: which runs fail with the why and which pass through unchanged, in order.

use super::ruff_runs_failed::ruff_runs_failed;
use engines::{NotAvailableCause, RuleRun};
use rules::{Engine, Finding, Kind, RelPath, RuleOutcome, Severity};

#[test]
fn ruff_runs_failed_rows() {
    let why = "cannot make the stripped copy of the ruff settings /repo/pyproject.toml: denied";
    let finding = Finding::new(
        "q",
        (Engine::Ruff, Kind::Quality, Severity::Error),
        RelPath::new("a.py"),
        1,
        Some(8),
        "`os` imported but unused",
        "Remove the import.",
    );
    let run = |id: &str, engine: Engine, outcome: RuleOutcome| RuleRun::new(id.to_string(), engine, outcome, Some(10));
    let failed = |id: &str, engine: Engine, code: Option<i32>, stderr: &str| RuleOutcome::Failed {
        rule: id.to_string(),
        engine,
        code,
        stderr: stderr.to_string(),
        errors: Vec::new(),
    };
    let not_available = RuleOutcome::NotAvailable { rule: "absent".into(), engine: Engine::Ruff, why: "ruff not found".into() };
    let rows: Vec<(&str, RuleRun, RuleRun)> = vec![
        (
            "ruff with findings: failed with the why, findings dropped",
            run("q", Engine::Ruff, RuleOutcome::Findings(vec![finding.clone()])),
            run("q", Engine::Ruff, failed("q", Engine::Ruff, None, why)),
        ),
        (
            "ruff clean: failed with the why",
            run("clean", Engine::Ruff, RuleOutcome::Findings(vec![])),
            run("clean", Engine::Ruff, failed("clean", Engine::Ruff, None, why)),
        ),
        (
            "another engine's findings: unchanged",
            run("sg", Engine::AstGrep, RuleOutcome::Findings(vec![finding.clone()])),
            run("sg", Engine::AstGrep, RuleOutcome::Findings(vec![finding])),
        ),
        (
            "ruff failed: unchanged",
            run("broken", Engine::Ruff, failed("broken", Engine::Ruff, Some(2), "ruff: parse error")),
            run("broken", Engine::Ruff, failed("broken", Engine::Ruff, Some(2), "ruff: parse error")),
        ),
        (
            "ruff not available: unchanged",
            run("absent", Engine::Ruff, not_available.clone()).with_cause(NotAvailableCause::EngineNotOnPath),
            run("absent", Engine::Ruff, not_available).with_cause(NotAvailableCause::EngineNotOnPath),
        ),
        (
            "ruff with no files: unchanged",
            run("none", Engine::Ruff, RuleOutcome::Findings(vec![])).with_no_files("no python file"),
            run("none", Engine::Ruff, RuleOutcome::Findings(vec![])).with_no_files("no python file"),
        ),
    ];
    let names: Vec<&str> = rows.iter().map(|(name, _, _)| *name).collect();
    let (given, expected): (Vec<RuleRun>, Vec<RuleRun>) = rows.into_iter().map(|(_, given, expected)| (given, expected)).unzip();
    let got = ruff_runs_failed(given, why);
    assert_eq!(got.len(), expected.len());
    for ((name, got), expected) in names.into_iter().zip(got).zip(expected) {
        assert_eq!(got, expected, "{name}");
    }
}
