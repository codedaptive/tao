// codechi:test zit
use super::real_ports::real_ports;
use super::real_report_ports::real_report_ports;
use crate::app::{run_case::run_case, BaselineWorld};
use crate::output::CaseVerdict;
use engines::{CheckedRules, RuleRun};
use rules::{CaseFile, Engine, ExpectedFinding, Rule, RuleCases, RuleOutcome};

pub(super) fn cases() -> RuleCases {
    RuleCases {
        failing: vec![CaseFile { path: "a.py".into(), text: "import os\n" }],
        passing: vec![CaseFile { path: "a.py".into(), text: "pass\n" }],
        expected: ExpectedFinding { rule_id: "q".into(), path: "a.py".into(), line: 1 },
    }
}

#[test]
fn conditions_no_matching_run() {
    let world = BaselineWorld {
        make_folder: &|| Ok("case".into()), write_file: &|_, _| Ok(()), remove_folder: &|_| Ok(()),
        run_rules: &|_, _, _, _| CheckedRules {
            runs: vec![RuleRun::new("other".into(), Engine::Ruff, RuleOutcome::Findings(vec![]), None)],
            engines: vec![],
        },
        ..BaselineWorld::real(real_ports(), real_report_ports())
    };
    let files = cases();
    let got = run_case(&Rule::new("q", Engine::Ruff, "F401"), false, &files.passing, &files.expected, &world, &mut vec![]);
    assert!(matches!(got, CaseVerdict::Broken { why } if why == "the rule was not run"));
}
