// codechi:test zut
use crate::resume_outcome::resume_outcome;
use std::fs::File;

#[test]
fn resume_outcome_cases() {
    let mut failed = Vec::new();
    for (name, previous, ok) in [
        ("zero", 0, true),
        ("one", 1, true),
        ("below maximum", u32::MAX - 1, true),
        ("maximum", u32::MAX, false),
    ] {
        let primed = File::open("").unwrap_err().raw_os_error();
        let wrong = !matches!(primed, Some(code) if code != 0)
            || match resume_outcome(previous) {
                Ok(()) => !ok,
                Err(error) => ok || error.raw_os_error() != primed,
            };
        if wrong {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
