// codechi:test zut
//! ZUT for rule_run.rs: plain data; equality covers every field, a run that printed nothing is not one that did not
//! run, a run flagged for having no files is not a plain clean one, and no files checked is not files not known.

use super::RuleRun;
use rules::{Engine, RuleOutcome};

fn run(raw_chars: Option<usize>) -> RuleRun {
    RuleRun::new("none-compare".to_string(), Engine::Ruff, RuleOutcome::Findings(Vec::new()), raw_chars)
}

#[test]
fn rule_runs_compare_by_every_field() {
    assert_eq!(run(Some(12)), run(Some(12)).clone());
    assert_ne!(run(Some(12)), run(Some(13)));
    assert_ne!(run(Some(0)), run(None));
    assert_ne!(run(None), RuleRun::new("other".to_string(), Engine::Ruff, RuleOutcome::Findings(Vec::new()), None));
    assert_ne!(run(None), RuleRun::new("none-compare".to_string(), Engine::SwiftLint, RuleOutcome::Findings(Vec::new()), None));
    let failed =
        RuleOutcome::Failed { rule: "none-compare".to_string(), engine: Engine::Ruff, code: None, stderr: "x".to_string() };
    assert_ne!(run(None), RuleRun::new("none-compare".to_string(), Engine::Ruff, failed, None));
    assert_ne!(run(None).with_files(Vec::new()), run(None));
}
