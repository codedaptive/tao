//! Unit tests for probe_failure.rs, probe_failure_display.rs and probe_failure_matches.rs: each variant's text, and which
//! texts `ProbeFailure::matches` recognises.

use crate::probe_failure::ProbeFailure;

#[test]
fn probe_failure_displays_its_text_and_matches_only_those_texts() {
    let failed = |code| ProbeFailure::Failed { program: "ruff".to_string(), args: "--version".to_string(), code };
    let shown = [
        (ProbeFailure::NotInstalled, "not installed"),
        (ProbeFailure::NoAnswer("boom".to_string()), "no answer: boom"),
        (ProbeFailure::NoVersion, "no version printed"),
        (failed(Some(2)), "`ruff --version` failed with exit Some(2)"),
        (failed(None), "`ruff --version` failed with exit None"),
    ];
    for (failure, want) in shown {
        assert_eq!(failure.to_string(), want, "display of {want:?}");
        assert!(ProbeFailure::matches(want), "{want:?} is recognised");
    }
    for word in ["0.9.1", "ruff 0.9.1", "not installed yet", "`ruff --version` failed with exit 2"] {
        assert!(!ProbeFailure::matches(word), "{word:?} is not a probe failure");
    }
}
