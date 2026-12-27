// codechi:test zut
use super::{NotAvailableCause, RuleRun, Skipped};
use rules::{Engine, RelPath, RuleOutcome};

fn entry(path: &str) -> Skipped {
    Skipped {
        rule: "r".into(),
        engine: Engine::ShellCheck,
        path: RelPath::new(path),
        why: "parse error".into(),
    }
}

#[test]
fn with_skipped_keeps_the_given_order_and_all_other_fields() {
    for (given, expected) in [
        (vec![], vec![]),
        (vec![entry("x.sh"), entry("x.sh")], vec![entry("x.sh"), entry("x.sh")]),
        (vec![entry("z.sh"), entry("a.sh")], vec![entry("z.sh"), entry("a.sh")]),
    ] {
        let run = RuleRun::new("r".into(), Engine::ShellCheck, RuleOutcome::Findings(vec![]), Some(7))
            .with_no_files("why")
            .with_cause(NotAvailableCause::Other)
            .with_files(vec![RelPath::new("ok.sh")])
            .with_skipped(vec![entry("old.sh")]);
        assert_eq!(run.with_skipped(given), RuleRun {
            rule: "r".into(),
            engine: Engine::ShellCheck,
            outcome: RuleOutcome::Findings(vec![]),
            raw_chars: Some(7),
            no_files: Some("why".into()),
            not_available_cause: Some(NotAvailableCause::Other),
            files: Some(vec![RelPath::new("ok.sh")]),
            skipped: expected,
            uncertain: vec![],
            reads: None,
        });
    }
}
