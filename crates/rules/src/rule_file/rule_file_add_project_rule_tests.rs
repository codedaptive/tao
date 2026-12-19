// codechi:test zut
use crate::{Engine, Rule, RuleFile};

#[test]
fn add_project_rule() {
    let rule = |id, position| Rule { position, ..Rule::new(id, Engine::Ruff, "E1") };
    for (label, project, expected) in [
        ("append", Some(rule("a", 7)), vec![("c", 4), ("b", 5), ("a", 7)]),
        ("none", None, vec![("c", 4), ("b", 5)]),
    ] {
        let mut file = RuleFile::new(".".into());
        file.rules = vec![rule("c", 4), rule("b", 5)];
        file.add_project_rule(project);
        let actual: Vec<_> = file.rules.iter().map(|r| (r.id.as_str(), r.position)).collect();
        assert_eq!(actual, expected, "{label}");
    }
}
