// codechi:test zit
use super::real_ports::real_ports;
use super::home::Home;
use crate::app::{ruff_not_read_at::ruff_not_read_at, RuffNotRead};
use engines::{CheckedRules, RuleRun};
use rules::{Engine, Rule, RuleFile, RuleOutcome};

#[test]
fn conditions_ruff_fallbacks() {
    let home = Home::new();
    std::fs::create_dir(home.0.join("nested")).unwrap();
    std::fs::write(home.0.join("nested/ruff.toml"), "line-length = 88\n").unwrap();
    let checked = CheckedRules {
        runs: vec![RuleRun::new("q".into(), Engine::Ruff, RuleOutcome::Findings(vec![]), None)], engines: vec![],
    };
    let mut file = RuleFile::new(home.0.canonicalize().unwrap());
    for (case, top) in [("not git", file.folder.clone()), ("missing top", file.folder.join("missing"))] {
        let mut rule = Rule::new("q", Engine::Ruff, "F401");
        rule.config = Some(top.join("chosen.toml").display().to_string());
        file.rules = vec![rule];
        let expected = RuffNotRead { completed: true, unread: vec![], passed: vec!["chosen.toml".into()] };
        assert_eq!(ruff_not_read_at(&file, &top, &checked, real_ports()), expected, "{case}");
    }
}
