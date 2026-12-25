// codechi:test zut
//! ZUT for unrun.rs: a run per rule carrying the outcome given, with no count and no files; each engine once.

use crate::types::{CheckedRules, EngineVersion, RuleRun};
use crate::unrun::unrun;
use rules::{Engine, Rule, RuleFile, RuleOutcome};
use std::path::PathBuf;

#[test]
fn each_rule_carries_its_outcome_and_each_engine_is_listed_once() {
    let mut file = RuleFile::new(PathBuf::from("/repo"));
    file.rules = vec![Rule::new("a", Engine::Ruff, "E711"), Rule::new("b", Engine::Clippy, "x"), Rule::new("c", Engine::Ruff, "F401")];
    let outcome = |rule: &Rule| RuleOutcome::Failed { rule: rule.id.clone(), engine: rule.engine, code: Some(3), stderr: "gone".into(), errors: Vec::new() };
    let failed = |id: &str, engine| {
        let outcome = RuleOutcome::Failed { rule: id.into(), engine, code: Some(3), stderr: "gone".into(), errors: Vec::new() };
        RuleRun::new(id.into(), engine, outcome, None).with_files(Vec::new())
    };
    let want = CheckedRules {
        runs: vec![failed("a", Engine::Ruff), failed("b", Engine::Clippy), failed("c", Engine::Ruff)],
        engines: vec![
            EngineVersion { engine: Engine::Ruff, version: None },
            EngineVersion { engine: Engine::Clippy, version: None },
        ],
    };
    assert_eq!(unrun(&file, &outcome), want);
}
