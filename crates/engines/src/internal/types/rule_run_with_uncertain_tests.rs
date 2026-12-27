// codechi:test zut
use super::{NotAvailableCause, RuleRun, Skipped, Uncertain};
use rules::{Engine, RelPath, RuleOutcome};

fn entry(path: &str) -> Uncertain {
    Uncertain {
        rule: "r".into(),
        engine: Engine::SwiftLint,
        path: RelPath::new(path),
        why: "disables a".into(),
    }
}

#[test]
fn with_uncertain_keeps_the_given_order_and_all_other_fields() {
    let skipped = Skipped { rule: "r".into(), engine: Engine::SwiftLint, path: RelPath::new("s.swift"), why: "w".into() };
    for (given, expected) in [
        (vec![], vec![]),
        (vec![entry("a/.swiftlint.yml"), entry("a/.swiftlint.yml")], vec![entry("a/.swiftlint.yml"), entry("a/.swiftlint.yml")]),
        (vec![entry("z/.swiftlint.yml"), entry("a/.swiftlint.yml")], vec![entry("z/.swiftlint.yml"), entry("a/.swiftlint.yml")]),
    ] {
        let run = RuleRun::new("r".into(), Engine::SwiftLint, RuleOutcome::Findings(vec![]), Some(7))
            .with_no_files("why")
            .with_cause(NotAvailableCause::Other)
            .with_files(vec![RelPath::new("ok.swift")])
            .with_skipped(vec![skipped.clone()])
            .with_uncertain(vec![entry("old/.swiftlint.yml")]);
        assert_eq!(run.with_uncertain(given), RuleRun {
            rule: "r".into(),
            engine: Engine::SwiftLint,
            outcome: RuleOutcome::Findings(vec![]),
            raw_chars: Some(7),
            no_files: Some("why".into()),
            not_available_cause: Some(NotAvailableCause::Other),
            files: Some(vec![RelPath::new("ok.swift")]),
            skipped: vec![skipped.clone()],
            uncertain: expected,
            reads: None,
        });
    }
}
