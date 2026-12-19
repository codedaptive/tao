// codechi:test zit
use super::import_restore_tests::{Fixture, SETTINGS};
use crate::app::plan_import::plan_import;
use engines::ruff::SettingsVerdict;
use rules::{Engine, Rule, RuleFile};
use std::fs;

#[test]
fn plan_boundaries() {
    for (label, file, settings, token) in [
        ("selectors only", "ruff.toml", "select = ['F']", None),
        ("occupied", "ruff.toml", SETTINGS, Some("tao-ruff.toml")),
        ("selector type", "ruff.toml", "select = 1", Some("select")),
        ("id conflict", "ruff.toml", SETTINGS, Some("ruff-f")),
        ("read rules", "ruff.toml", SETTINGS, Some("tao.toml")),
        ("edit rules", "ruff.toml", SETTINGS, Some("tao.toml")),
        ("inline", "pyproject.toml", "tool.ruff = { select = ['F'] }", Some("pyproject.toml")),
    ] {
        let f = Fixture::new();
        let rules = f.project.join("tao.toml");
        let mut rf = RuleFile::new(f.project.clone());
        f.write(file, settings);
        match label {
            "occupied" => f.write("tao-ruff.toml", "keep"),
            "id conflict" => rf.rules.push(Rule::new("ruff-f", Engine::Ruff, "B")),
            "read rules" => fs::remove_file(&rules).unwrap(),
            "edit rules" => f.write("tao.toml", "["),
            _ => {}
        }
        let plan = plan_import(&rules, &rf, &f.project, &|_| SettingsVerdict::Accepted);
        match token {
            Some(token) => assert!(plan.unwrap_err().what.contains(token), "{label}"),
            None => {
                let plan = plan.unwrap();
                assert!(plan.tao_ruff.is_none() && plan.edit.text.contains("ruff-f"), "{label}");
            }
        }
    }
}
