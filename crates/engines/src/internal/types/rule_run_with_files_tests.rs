// codechi:test rit
//! Unit test for rule_run_with_files.rs: the files are set sorted and without duplicates, and nothing else changes.

use super::{NotAvailableCause, RuleRun};
use rules::{Engine, RelPath, RuleOutcome};

fn paths(names: &[&str]) -> Vec<RelPath> {
    names.iter().map(|name| RelPath::new(name)).collect()
}

#[test]
fn with_files_sets_the_files_sorted_and_deduplicated_and_keeps_every_other_field() {
    let rows: [(&str, Vec<RelPath>, Vec<RelPath>); 3] = [
        ("unsorted with a duplicate", paths(&["src/b.py", "a.py", "src/b.py", "src/a.py"]), paths(&["a.py", "src/a.py", "src/b.py"])),
        ("empty", Vec::new(), Vec::new()),
        ("one file", paths(&["lib/x.sh"]), paths(&["lib/x.sh"])),
    ];
    for (name, given, want) in rows {
        let got = RuleRun::new("r".to_string(), Engine::Ruff, RuleOutcome::Findings(Vec::new()), Some(5))
            .with_no_files("why")
            .with_cause(NotAvailableCause::Other)
            .with_files(given);
        assert_eq!(got, RuleRun {
            rule: "r".to_string(),
            engine: Engine::Ruff,
            outcome: RuleOutcome::Findings(Vec::new()),
            raw_chars: Some(5),
            no_files: Some("why".to_string()),
            not_available_cause: Some(NotAvailableCause::Other),
            files: Some(want),
            skipped: Vec::new(),
            reads: None,
        }, "{name}");
    }
}
