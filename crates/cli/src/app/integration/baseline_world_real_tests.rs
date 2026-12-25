// codechi:test zit
use super::real_ports::real_ports;
use super::real_report_ports::real_report_ports;
use super::home::Home;
use crate::app::{run_baseline_test, BaselineWorld};
use crate::BaselineArgs;
use rules::{CaseFile, Engine, ExpectedFinding, Rule, RuleCases};

#[test]
fn conditions_commit_lock() {
    let world = BaselineWorld::real(real_ports(), real_report_ports());
    let repo = Home((world.make_folder)().unwrap());
    std::fs::write(repo.0.join(".git/HEAD.lock"), "held").unwrap();
    let error = (world.commit_all)(&repo.0).unwrap_err();
    assert!(error.to_string().contains("git commit"), "{error}");
}

#[test]
fn baseline_io_failures() {
    let home = Home::new();
    let world = BaselineWorld::real(real_ports(), real_report_ports());
    let file = home.0.join("file");
    std::fs::write(&file, "original").unwrap();
    assert!((world.write_file)(&file.join("child"), "").is_err(), "blocked parent");
    assert!((world.write_file)(&home.0, "").is_err(), "directory");
    assert!((world.remove_folder)(&home.0.join("missing")).is_err(), "missing");
    let error = (world.commit_all)(&home.0.join("missing")).unwrap_err();
    assert!(error.to_string().contains("git add"), "stage error");
}

#[test]
fn baseline_change_real_sees_new_file_after_base_run() {
    let mut rule = Rule::new("new-file", Engine::AstGrep, "new-file.yml");
    rule.only_with_base = true;
    rule.embedded_text = Some("id: new-file\nlanguage: python\nrule:\n  pattern: print('bad')\n");
    rule.embedded_cases = Some(RuleCases {
        failing: vec![CaseFile { path: "new.py".into(), text: "print('bad')\n" }],
        passing: vec![CaseFile { path: "existing.py".into(), text: "print('good')\n" }],
        expected: ExpectedFinding { rule_id: "new-file".into(), path: "new.py".into(), line: 1 },
    });
    let rules_of = |_: &str| Ok(vec![rule.clone()]);
    let world = BaselineWorld { rules_of: &rules_of, ..BaselineWorld::real(real_ports(), real_report_ports()) };
    let args = BaselineArgs { set: Some("const@1".into()), json: false };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit = run_baseline_test(&args, &world, &mut out, &mut err);
    let text = String::from_utf8(out).unwrap();
    let stderr = String::from_utf8(err).unwrap();
    assert_eq!(exit, 0, "stdout:\n{text}\nstderr:\n{stderr}");
    assert!(text.lines().any(|line| line == "const@1 new-file (ast-grep): holds"), "stdout:\n{text}\nstderr:\n{stderr}");
    assert!(text.lines().any(|line| line == "1 rules: 1 hold, 0 broken, 0 not available, 0 not applicable"), "stdout:\n{text}\nstderr:\n{stderr}");
}
