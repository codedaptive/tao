// codechi:test zut
//! ZUT for base_compared.rs: the base run merged into the head's outcomes, from literal runs.

use super::base_compared::base_compared;
use engines::RuleRun;
use report::Oid;
use rules::{Engine, Finding, Kind, RelPath, RuleOutcome, Severity};

const HEX: &str = "0123456789abcdef0123456789abcdef01234567";

type Outcomes = Vec<(String, RuleOutcome)>;

fn finding(rule: &str, line: u32) -> Finding {
    let what = "unused import";
    Finding::new(rule, (Engine::Ruff, Kind::Quality, Severity::Error), RelPath::new("a.py"), line, None, what, "Fix it.")
}

fn findings(rule: &str, lines: &[u32]) -> RuleOutcome {
    RuleOutcome::Findings(lines.iter().map(|&line| finding(rule, line)).collect())
}

fn base_run(rule: &str, outcome: RuleOutcome) -> RuleRun {
    RuleRun::new(rule.to_string(), Engine::Ruff, outcome, None)
}

/// The head: `q` with findings on lines 1 and 2, `r` with one on line 3.
fn head() -> Outcomes {
    vec![("q".to_string(), findings("q", &[1, 2])), ("r".to_string(), findings("r", &[3]))]
}

fn failed_on_base(rule: &str, stderr: &str, errors: &[&str]) -> RuleOutcome {
    RuleOutcome::Failed {
        rule: rule.to_string(),
        engine: Engine::Ruff,
        code: None,
        stderr: stderr.to_string(),
        errors: errors.iter().map(|line| line.to_string()).collect(),
    }
}

#[test]
fn base_compared_gives_the_base_findings_and_fails_a_rule_whose_base_run_did_not_end_in_findings() {
    let failed = |errors: Vec<String>| RuleOutcome::Failed {
        rule: "q".into(),
        engine: Engine::Ruff,
        code: Some(2),
        stderr: "ruff: bad config".into(),
        errors,
    };
    let absent = RuleOutcome::NotAvailable { rule: "r".into(), engine: Engine::Ruff, why: "ruff 0.1 is too old".into() };
    let rows: Vec<(&str, Vec<RuleRun>, Outcomes, Vec<Finding>, bool)> = vec![
        (
            "findings on the base, in run order",
            vec![base_run("r", findings("r", &[9])), base_run("q", findings("q", &[5, 6]))],
            head(),
            vec![finding("r", 9), finding("q", 5), finding("q", 6)],
            false,
        ),
        ("no base runs", vec![], head(), vec![], false),
        ("a base run with no findings", vec![base_run("q", findings("q", &[]))], head(), vec![], false),
        (
            "a failed base run with no errors",
            vec![base_run("q", failed(vec![])), base_run("r", findings("r", &[4]))],
            vec![
                ("q".to_string(), failed_on_base("q", &format!("on the base {HEX}: ruff: bad config"), &[])),
                ("r".to_string(), findings("r", &[3])),
            ],
            vec![finding("r", 4)],
            true,
        ),
        (
            "a failed base run with errors: a line naming the base, then each line unchanged",
            vec![base_run("q", failed(vec!["a: x.rs:1:1: error[E0425]: nope".into(), "b: y.rs:2:2: error: bad".into()]))],
            vec![
                (
                    "q".to_string(),
                    failed_on_base(
                        "q",
                        "on the base 0123456789abcdef0123456789abcdef01234567: ruff: bad config",
                        &[
                            "on the base 0123456789abcdef0123456789abcdef01234567:",
                            "a: x.rs:1:1: error[E0425]: nope",
                            "b: y.rs:2:2: error: bad",
                        ],
                    ),
                ),
                ("r".to_string(), findings("r", &[3])),
            ],
            vec![],
            true,
        ),
        (
            "a base run not available",
            vec![base_run("r", absent)],
            vec![
                ("q".to_string(), findings("q", &[1, 2])),
                ("r".to_string(), failed_on_base("r", &format!("on the base {HEX}: ruff 0.1 is too old"), &[])),
            ],
            vec![],
            true,
        ),
        (
            "a base run of an id the head lacks",
            vec![base_run("x", findings("x", &[7])), base_run("y", failed_on_base("y", "boom", &[]))],
            head(),
            vec![],
            false,
        ),
    ];
    let oid = Oid::parse(HEX).unwrap();
    for (name, base_runs, outcomes, base_findings, failed) in rows {
        assert_eq!(base_compared(head(), base_runs, &oid), (outcomes, base_findings, failed), "{name}");
    }
}
