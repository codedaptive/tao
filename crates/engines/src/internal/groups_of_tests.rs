// codechi:test rit
//! Unit tests for groups_of.rs: rules written by hand, the folder unresolved so `clippy_conf_free` is never asked; the host
//! panics on any run. Sharing with the conf asked is the zone integration test integration/run_rules_listed_conf_tests.rs.

use crate::groups_of::groups_of;
use crate::host::Host;
use crate::types::Stop;
use procio::{Cmd, Output, ProcError};
use rules::{Rule, RuleFile};
use std::cell::Cell;
use std::path::Path;

const RULES: &str = r#"version = 1
[[rule]]
id = "e711"
engine = "ruff"
check = "E711"
fix = "f"
[[rule]]
id = "dup"
engine = "pylint"
check = "R0801"
fix = "f"
[[rule]]
id = "e501"
engine = "ruff"
check = "E501"
fix = "f"
[[rule]]
id = "nesting"
engine = "clippy"
check = "clippy::excessive_nesting"
params = { max_nesting = 3 }
fix = "f"
[[rule]]
id = "plain"
engine = "clippy"
check = "clippy::needless_return"
fix = "f"
"#;

fn no_run(cmd: &Cmd) -> Result<Output, ProcError> {
    panic!("nothing may run: {cmd:?}")
}

#[test]
fn groups_of_cases() {
    let all = RuleFile::parse(RULES, Path::new(".")).unwrap().rules;
    let pick = |ids: &[&str]| -> Vec<Rule> { ids.iter().map(|id| all.iter().find(|rule| rule.id == *id).unwrap().clone()).collect() };
    let cases: [(&str, &[&str], Vec<Vec<usize>>); 3] = [
        ("two ruff rules share", &["e711", "e501"], vec![vec![0, 1]]),
        ("an apart pylint rule is alone between them", &["e711", "dup", "e501"], vec![vec![0, 2], vec![1]]),
        ("a dir threshold, no conf answer: alone", &["nesting", "plain"], vec![vec![0], vec![1]]),
    ];
    let unresolved = Stop::Failed { code: None, stderr: "no folder".into() };
    let host = Host { run: &no_run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
    for (label, ids, expected) in cases {
        assert_eq!(groups_of(&pick(ids), Err(&unresolved), &host), expected, "{label}");
    }
}
