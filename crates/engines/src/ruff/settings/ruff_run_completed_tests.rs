// codechi:test zut
use super::ruff_run_completed;
use crate::types::{CheckedRules, NotAvailableCause, RuleRun};
use rules::{Engine, Finding, Kind, RelPath, RuleOutcome, Severity};

#[test]
fn ruff_run_completed_rows() {
    let run = |id: &str, engine, outcome| RuleRun::new(id.into(), engine, outcome, None);
    let failed = |id: &str| RuleOutcome::Failed { rule: id.into(), engine: Engine::Ruff, code: None, stderr: "x".into(), errors: Vec::new() };
    let rows = [
        ("a ruff run with findings", vec![run("r", Engine::Ruff, RuleOutcome::Findings(vec![]))], true),
        ("nonempty findings", vec![run("r", Engine::Ruff, RuleOutcome::Findings(vec![Finding::new(
            "r", (Engine::Ruff, Kind::Quality, Severity::Warning), RelPath::new("a.py"),
            Some(1), Some(1), "unused import", "remove import",
        )]))], true),
        ("no runs", vec![], false),
        (
            "ruff not available",
            vec![run(
                "r",
                Engine::Ruff,
                RuleOutcome::NotAvailable { rule: "r".into(), engine: Engine::Ruff, why: "ruff not found".into() },
            ).with_cause(NotAvailableCause::EngineNotOnPath)],
            false,
        ),
        ("ruff failed", vec![run("r", Engine::Ruff, failed("r"))], false),
        ("ruff with no files", vec![run("r", Engine::Ruff, RuleOutcome::Findings(vec![])).with_no_files("none")], false),
        ("only another engine", vec![run("c", Engine::Clippy, RuleOutcome::Findings(vec![]))], false),
        (
            "one ruff failed, one completed",
            vec![run("a", Engine::Ruff, failed("a")), run("b", Engine::Ruff, RuleOutcome::Findings(vec![]))],
            true,
        ),
    ];
    let mut wrong = Vec::new();
    for (name, runs, expected) in rows {
        if ruff_run_completed(&CheckedRules { runs, engines: vec![] }) != expected {
            wrong.push(name);
        }
    }
    assert!(wrong.is_empty(), "wrong rows: {wrong:?}");
}
