// codechi:test rit
use super::{NotAvailableCause, RuleRun};
use rules::{Engine, RelPath, RuleOutcome};

#[test]
fn with_reads_sorts_and_deduplicates_only_the_reads() {
    let rows: [(&[&str], &[&str]); 4] = [
        (&["z", "a", "z"], &["a", "z"]),
        (&[], &[]),
        (&["setup.cfg"], &["setup.cfg"]),
        (&["setup.cfg", "/home/u/.pylintrc", ".pylintrc"], &[".pylintrc", "/home/u/.pylintrc", "setup.cfg"]),
    ];
    let run = RuleRun::new("r".into(), Engine::Ruff, RuleOutcome::Findings(vec![]), Some(5))
        .with_cause(NotAvailableCause::Other)
        .with_no_files("why")
        .with_files(vec![RelPath::new("a.py")])
        .with_reads(vec![RelPath::new("old.cfg")]);
    for (given, want) in rows {
        let got = run.clone().with_reads(given.iter().map(|p| RelPath::new(p)).collect());
        let reads = Some(want.iter().map(|p| RelPath::new(p)).collect());
        assert_eq!(got, RuleRun { reads, ..run.clone() }, "{given:?}");
    }
}
