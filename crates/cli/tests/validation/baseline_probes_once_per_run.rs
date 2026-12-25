// codechi:test rit
use crate::newer_ruff_repo::Repo;
use std::fs;
use toml::{Table, Value};

const SET: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../rules/baseline/house/1/set.toml");

#[test]
fn baseline_probes_ruff_once_per_run() {
    let repo = Repo::new();
    let output = repo.run(env!("CARGO_BIN_EXE_cctao"), &["baseline", "test", "--set", "house@1", "--json"]);
    assert!(output.code.is_some(), "{}", String::from_utf8_lossy(&output.stderr));
    let expected = ruff_runs(&fs::read_to_string(SET).unwrap().parse::<Table>().unwrap());
    assert!(expected > 1, "house@1 makes {expected} ruff runs, too few to tell per run from per command");
    let probes = fs::read_to_string(repo.0.join("probes")).unwrap().lines().count();
    assert_eq!(probes, expected, "{probes} ruff version probes for {expected} ruff runs");
}

fn ruff_runs(set: &Table) -> usize {
    let rules = set["rule"].as_array().unwrap().iter();
    rules
        .filter(|rule| rule.get("engine").and_then(Value::as_str) == Some("ruff"))
        .map(|rule| {
            let required = rule.get("required_params").and_then(Value::as_array).into_iter().flatten();
            let names: Vec<&str> = required.map(|param| param["name"].as_str().unwrap()).collect();
            let cases = ["failing", "passing"].into_iter().filter_map(|key| rule.get(key));
            let applicable = cases.filter(|case| {
                names.iter().all(|name| case.get("params").is_some_and(|params| params.get(*name).is_some()))
            });
            let with_base = rule.get("only_with_base").and_then(Value::as_bool) == Some(true);
            applicable.count() * if with_base { 2 } else { 1 }
        })
        .sum()
}
