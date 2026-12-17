// codechi:test zut
use super::ruff_project_fixed;
use crate::types::RuleRun;
use rules::{Engine, Finding, Kind, RelPath, RuleOutcome, Severity};

#[test]
fn ruff_project_fixed_rewrites_only_the_project_finding() {
    for (id, what, fix, want_what, want_fix) in [
        ("ruff-project", "F401 `os` imported but unused", "Follow ruff's advice for <code>, or turn it off in tao.toml.", "`os` imported but unused", "Follow ruff's advice for F401, or turn it off in tao.toml."),
        ("other", "F401 `os` imported but unused", "Follow ruff's advice for <code>, or turn it off in tao.toml.", "F401 `os` imported but unused", "Follow ruff's advice for <code>, or turn it off in tao.toml."),
    ] {
        let finding = Finding { rule: id.into(), engine: Engine::Ruff, kind: Kind::Quality, severity: Severity::Warning, owner: None, path: RelPath::new("example.py"), line: Some(1), col: Some(8), what: what.into(), fix: fix.into() };
        let run = RuleRun::new(id.into(), Engine::Ruff, RuleOutcome::Findings(vec![finding]), Some(12));
        let got = ruff_project_fixed(run);
        let RuleOutcome::Findings(findings) = got.outcome else { panic!("expected findings: {id}") };
        assert_eq!(findings.len(), 1, "{id}");
        assert_eq!((&*findings[0].what, &*findings[0].fix), (want_what, want_fix), "{id}");
        assert_eq!((got.rule.as_str(), got.raw_chars), (id, Some(12)), "{id}");
    }
}
