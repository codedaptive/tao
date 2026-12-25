// codechi:test zut
use super::completed_findings;
use crate::types::{CheckedRules, NotAvailableCause, RuleRun};
use rules::{Engine, Finding, Kind, RelPath, RuleOutcome, Severity};

#[test]
fn completed_findings_rows() {
    let finding = Finding::new("r", (Engine::Ruff, Kind::Quality, Severity::Error), RelPath::new("a.py"), 1, Some(1), "unused import", "remove import");
    let run = |id: &str, outcome| RuleRun::new(id.into(), Engine::Ruff, outcome, None);
    let rows = [
        ("findings", vec![run("r", RuleOutcome::Findings(vec![finding.clone()]))], Some(vec![finding])),
        ("clean", vec![run("r", RuleOutcome::Findings(vec![]))], Some(vec![])),
        ("no files", vec![run("r", RuleOutcome::Findings(vec![])).with_no_files("no matching files")], None),
        ("not available", vec![run("r", RuleOutcome::NotAvailable { rule: "r".into(), engine: Engine::Ruff, why: "ruff not found".into() }).with_cause(NotAvailableCause::EngineNotOnPath)], None),
        ("failed", vec![run("r", RuleOutcome::Failed {
            rule: "r".into(), engine: Engine::Ruff, code: Some(2), stderr: "invalid settings".into(),
            errors: Vec::new(),
        })], None),
        ("no run", vec![run("other", RuleOutcome::Findings(vec![]))], None),
    ];
    let mut failed = Vec::new();
    for (name, runs, expected) in rows {
        if std::panic::catch_unwind(|| {
            let checked = CheckedRules { runs, engines: vec![] };
            assert_eq!(completed_findings(&checked, "r"), expected.as_deref(), "{name}");
        }).is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
