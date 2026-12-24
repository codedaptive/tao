// codechi:test zut
use crate::run_rules_at_base::run_rules_at_base;
use rules::{Engine, Rule, RuleFile, RuleOutcome};
use std::path::{Path, PathBuf};

#[test]
fn no_selected_rules_leave_only_distinct_unknown_ids() {
    let mut file = RuleFile::new(PathBuf::from("."));
    file.rules.push(Rule::new("known", Engine::Ruff, "E711"));
    for (ids, want) in [(vec![], vec![]), (vec!["z".into(), "a".into(), "z".into()], vec!["z", "a"])] {
        let checked = run_rules_at_base(&file, Path::new("."), &[], "unused", &ids, crate::fake_ports::fake_ports(), &mut std::io::sink());
        assert!(checked.engines.is_empty());
        assert_eq!(checked.runs.len(), want.len());
        for (run, id) in checked.runs.iter().zip(want) {
            assert_eq!(run.rule, id);
            assert!(matches!(run.outcome, RuleOutcome::Failed { code: None, .. }));
        }
    }
}
