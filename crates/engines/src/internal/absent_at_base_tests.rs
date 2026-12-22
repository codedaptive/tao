// codechi:test rit
//! Unit tests for absent_at_base.rs: every rule is findings, none, with no count and no files.

use crate::absent_at_base::absent_at_base;
use crate::types::{CheckedRules, EngineVersion, RuleRun};
use rules::{Engine, Rule, RuleFile, RuleOutcome};
use std::path::PathBuf;

#[test]
fn every_rule_is_findings_none() {
    let mut file = RuleFile::new(PathBuf::from("/repo"));
    file.rules = vec![Rule::new("a", Engine::Ruff, "E711"), Rule::new("b", Engine::Clippy, "x")];
    let none = |id: &str, engine| RuleRun::new(id.into(), engine, RuleOutcome::Findings(Vec::new()), None).with_files(Vec::new());
    let want = CheckedRules {
        runs: vec![none("a", Engine::Ruff), none("b", Engine::Clippy)],
        engines: vec![
            EngineVersion { engine: Engine::Ruff, version: None },
            EngineVersion { engine: Engine::Clippy, version: None },
        ],
    };
    assert_eq!(absent_at_base(&file), want);
}
