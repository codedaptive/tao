// codechi:test zit
use super::real_ports::real_ports;
use super::real_report_ports::real_report_ports;
use super::run_case_tests::cases;
use crate::app::{run_baseline_test::run_baseline_test, BaselineWorld};
use crate::BaselineArgs;
use engines::{CheckedRules, EngineVersion, RuleRun};
use rules::{Engine, Rule, RuleOutcome};

#[test]
fn conditions_empty_files_version() {
    for (case, raw, warn) in [("no count", None, false), ("zero count", Some(0), true)] {
        let mut rule = Rule::new("q", Engine::Ruff, "F401");
        rule.embedded_cases = Some(cases());
        let world = BaselineWorld {
            make_folder: &|| Ok("case".into()), write_file: &|_, _| Ok(()), remove_folder: &|_| Ok(()),
            rules_of: &|_| Ok(vec![rule.clone()]),
            run_rules: &|_, _, _, _| {
                let mut run = RuleRun::new("q".into(), Engine::Ruff, RuleOutcome::Findings(vec![]), raw);
                run.files = Some(vec![]);
                CheckedRules {
                    runs: vec![run], engines: vec![EngineVersion { engine: Engine::Ruff, version: Some("0.18.0".into()) }],
                }
            },
            ..BaselineWorld::real(real_ports(), real_report_ports())
        };
        let mut err = Vec::new();
        let args = BaselineArgs { set: Some("test@1".into()), json: false };
        run_baseline_test(&args, &world, &mut vec![], &mut err);
        assert_eq!(String::from_utf8(err).unwrap().contains("ruff 0.18.0"), warn, "{case}");
    }
}
