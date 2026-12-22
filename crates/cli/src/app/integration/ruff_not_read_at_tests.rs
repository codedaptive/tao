// codechi:test zit
use super::super::real_ports::real_ports;
use super::super::ruff_not_read_at::ruff_not_read_at;
use super::super::RuffNotRead;
use engines::{CheckedRules, RuleRun};
use rules::{Engine, RuleFile, RuleOutcome};
use std::path::Path;

#[test]
fn missing_rule_folder_gives_no_settings_report_even_for_a_completed_run() {
    let file = RuleFile::parse(
        "version = 1\nowner = 'core'\n[[rule]]\nid = 'q'\nengine = 'ruff'\ncheck = 'F401'\nfix = 'Remove the import.'",
        Path::new("."),
    ).unwrap();
    let checked = CheckedRules {
        runs: vec![RuleRun::new("q".into(), Engine::Ruff, RuleOutcome::Findings(vec![]), None)],
        engines: vec![],
    };
    assert_eq!(
        ruff_not_read_at(&file, Path::new("/nonexistent-cctao-zut"), &checked, real_ports()),
        RuffNotRead { completed: false, unread: vec![], passed: vec![] }
    );
}
