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
        ("inline", "pyproject.toml", "tool.ruff = { select = ['F'] }", Some("outside [tool.ruff] tables")),
        ("dotted", "pyproject.toml", "tool.ruff.select = ['F']", Some("outside [tool.ruff] tables")),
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
        let plan = plan_import(&host::Disk, &rules, &rf, &f.project, &|_| SettingsVerdict::Accepted);
        match token {
            Some(token) => assert!(plan.unwrap_err().what.contains(token), "{label}"),
            None => {
                let plan = plan.unwrap();
                assert!(plan.tao_ruff.is_none() && plan.edit.text.contains("ruff-f"), "{label}");
            }
        }
    }
}

#[test]
fn kept_values_write_back_as_toml() {
    let f = Fixture::new();
    f.write(
        "ruff.toml",
        r#"select = ["F"]
utc = 1979-05-27T07:32:00Z
offset = 1979-05-27T00:32:00-07:00
local_datetime = 1979-05-27T07:32:00
local_date = 1979-05-27
local_time = 07:32:00
leap_second = 1990-12-31T23:59:60Z
nanoseconds = 1979-05-27T00:32:00.999999999-07:00
not_a_number = nan
infinity = inf
"a b" = 1
"#,
    );
    let rules = f.project.join("tao.toml");
    let rf = RuleFile::new(f.project.clone());
    let plan = plan_import(&host::Disk, &rules, &rf, &f.project, &|_| SettingsVerdict::Accepted).unwrap();
    assert!(plan.cut.is_none());
    let (_, text) = plan.tao_ruff.unwrap();
    let mut actual: toml::Table = text.parse().unwrap();
    let mut expected: toml::Table = r#"
utc = 1979-05-27T07:32:00Z
offset = 1979-05-27T00:32:00-07:00
local_datetime = 1979-05-27T07:32:00
local_date = 1979-05-27
local_time = 07:32:00
leap_second = 1990-12-31T23:59:60Z
nanoseconds = 1979-05-27T00:32:00.999999999-07:00
not_a_number = nan
infinity = inf
"a b" = 1
"#
    .parse()
    .unwrap();
    assert!(actual.remove("not_a_number").unwrap().as_float().unwrap().is_nan());
    assert!(expected.remove("not_a_number").unwrap().as_float().unwrap().is_nan());
    assert_eq!(actual.len(), expected.len());
    for (key, value) in expected {
        assert_eq!(actual.get(&key), Some(&value), "{key}");
    }
}
