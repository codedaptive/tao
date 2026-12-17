// codechi:test zit
//! ZUT for probe_failure_matches.rs: which texts ProbeFailure::matches recognises.

use crate::probe_failure::ProbeFailure;

#[test]
fn probe_failure_matches_only_the_display_texts() {
    let rows = [
        ("not installed", true),
        ("no answer: boom", true),
        ("no version printed", true),
        ("`ruff --version` failed with exit Some(2)", true),
        ("`ruff --version` failed with exit None", true),
        ("0.9.1", false),
        ("ruff 0.9.1", false),
        ("not installed yet", false),
        ("`ruff --version` failed with exit 2", false),
    ];
    for (text, want) in rows {
        assert_eq!(ProbeFailure::matches(text), want, "matches({text:?})");
    }
}
