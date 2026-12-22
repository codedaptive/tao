// codechi:test zut
//! ZUT for probe_failure_display.rs: each ProbeFailure variant's text.

use crate::probe_failure::ProbeFailure;

#[test]
fn probe_failure_displays_each_variants_text() {
    let failed = |code| ProbeFailure::Failed { program: "ruff".to_string(), args: "--version".to_string(), code };
    let rows = [
        (ProbeFailure::NotInstalled, "not installed"),
        (ProbeFailure::NoAnswer("boom".to_string()), "no answer: boom"),
        (ProbeFailure::NoVersion, "no version printed"),
        (failed(Some(2)), "`ruff --version` failed with exit Some(2)"),
        (failed(None), "`ruff --version` failed with exit None"),
    ];
    for (failure, want) in rows {
        assert_eq!(failure.to_string(), want, "display of the row wanting {want:?}");
    }
}
