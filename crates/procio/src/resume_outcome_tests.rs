// codechi:test zut
use crate::resume_outcome::resume_outcome;

#[test]
fn resume_outcome_cases() {
    let mut failed = Vec::new();
    for (name, previous, ok) in [
        ("zero", 0, true),
        ("one", 1, true),
        ("below maximum", u32::MAX - 1, true),
        ("maximum", u32::MAX, false),
    ] {
        if resume_outcome(previous).is_ok() != ok {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
