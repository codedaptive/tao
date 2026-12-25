// codechi:test zut
use super::ruff_project_fixed;
use crate::types::RuleRun;
use rules::{Engine, Finding, Kind, RelPath, RuleOutcome, Severity};

#[test]
fn ruff_project_fixed_rewrites_only_the_project_finding() {
    let project = "ruff-project";
    let fix = "Follow ruff's advice for <code>, or turn it off in tao.toml.";
    let message = "F401 `os` imported but unused";
    let findings = |id: &str, what: &str, fix: &str| RuleOutcome::Findings(vec![Finding::new(
        id, (Engine::Ruff, Kind::Quality, Severity::Warning), RelPath::new("example.py"), Some(1), Some(8), what, fix,
    )]);
    let failure = RuleOutcome::Failed { rule: project.into(), engine: Engine::Ruff, code: Some(2), stderr: "bad config".into(), errors: Vec::new() };
    let mut failed = Vec::new();
    for (name, id, outcome, expected) in [
        ("project", project, findings(project, message, fix),
            findings(project, "`os` imported but unused", "Follow ruff's advice for F401, or turn it off in tao.toml.")),
        ("other", "other", findings("other", message, fix), findings("other", message, fix)),
        ("no space", project, findings(project, "F401", fix), findings(project, "F401", fix)),
        ("failed", project, failure.clone(), failure),
    ] {
        let got = ruff_project_fixed(RuleRun::new(id.into(), Engine::Ruff, outcome, Some(12)));
        if got.outcome != expected || got.rule != id || got.raw_chars != Some(12) {
            failed.push((name, got));
        }
    }
    assert!(failed.is_empty(), "wrong runs: {failed:?}");
}
