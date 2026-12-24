// codechi:test zut
//! ZUT for app/ruff_config_naming.rs: which ruff rules' `config` names the file the import moves, from rule files
//! built in code.

use super::ruff_config_naming::ruff_config_naming;
use rules::{Engine, Rule, RuleFile};
use std::path::{Path, PathBuf};

fn rule(id: &str, engine: Engine, config: Option<&str>) -> Rule {
    Rule { config: config.map(str::to_string), ..Rule::new(id, engine, "E") }
}

#[test]
fn ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file() {
    let rows: Vec<(&str, Vec<Rule>, Vec<Rule>, &str, Vec<&str>)> = vec![
        ("a rule naming the file", vec![rule("r1", Engine::Ruff, Some("ruff.toml"))], vec![], "/r/ruff.toml", vec!["r1"]),
        ("a rule naming another file", vec![rule("r1", Engine::Ruff, Some("tao-ruff.toml"))], vec![], "/r/ruff.toml", vec![]),
        ("a rule with no config", vec![rule("r1", Engine::Ruff, None)], vec![], "/r/ruff.toml", vec![]),
        ("./ruff.toml counts", vec![rule("r1", Engine::Ruff, Some("./ruff.toml"))], vec![], "/r/ruff.toml", vec!["r1"]),
        ("sub/../ruff.toml counts", vec![rule("r1", Engine::Ruff, Some("sub/../ruff.toml"))], vec![], "/r/ruff.toml", vec!["r1"]),
        ("../ruff.toml names the folder above", vec![rule("r1", Engine::Ruff, Some("../ruff.toml"))], vec![], "/ruff.toml", vec!["r1"]),
        ("a file in a subfolder", vec![rule("r1", Engine::Ruff, Some("py/pyproject.toml"))], vec![], "/r/py/pyproject.toml", vec!["r1"]),
        ("another engine's config is not counted", vec![rule("m1", Engine::AstGrep, Some("ruff.toml"))], vec![], "/r/ruff.toml", vec![]),
        (
            "rules, then not-applicable rules",
            vec![rule("r1", Engine::Ruff, Some("ruff.toml")), rule("r2", Engine::Ruff, Some("other.toml"))],
            vec![rule("tm-r3", Engine::Ruff, Some("./ruff.toml"))],
            "/r/ruff.toml",
            vec!["r1", "tm-r3"],
        ),
    ];
    let relative = (
        "leading .. distinguishes the parent from the relative root",
        vec![rule("parent", Engine::Ruff, Some("../x.toml")), rule("local", Engine::Ruff, Some("x.toml"))],
        vec![],
        "../x.toml",
        vec!["parent"],
    );
    for (folder, (name, rules, set_aside, file, want)) in rows.into_iter().map(|row| ("/r", row)).chain([(".", relative)]) {
        let rule_file = RuleFile { rules, not_applicable_rules: set_aside, ..RuleFile::new(PathBuf::from(folder)) };
        assert_eq!(ruff_config_naming(&rule_file, Path::new(file)), want, "{name}");
    }
}
