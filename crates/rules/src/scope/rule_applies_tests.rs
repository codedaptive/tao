// codechi:test zut

use crate::{Engine, RelPath, Rule, Scope};

fn rule(paths: &[&str], exclude: &[&str]) -> Rule {
    let paths: Vec<String> = paths.iter().map(|g| g.to_string()).collect();
    let exclude: Vec<String> = exclude.iter().map(|g| g.to_string()).collect();
    let scope = Scope::build(&paths, &exclude, None).unwrap();
    let mut rule = Rule::new("no-unwrap", Engine::Clippy, "clippy::unwrap_used");
    rule.paths = paths;
    rule.exclude = exclude;
    rule.fix = "Return a typed error.".to_string();
    rule.scope = scope;
    rule
}

fn applies(rule: &Rule, file: &str) -> bool {
    rule.applies(&RelPath::new(file))
}

#[test]
fn exclude_wins_over_include() {
    let r = rule(&["**/*.rs"], &["tests/**"]);
    assert!(applies(&r, "src/a.rs"));
    assert!(!applies(&r, "tests/a.rs"));
}
