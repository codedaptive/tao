//! Unit tests for report_engines.rs, using the engines crate's static entries: an entry's `tested` is false for a version newer
//! than the newest tested line (ruff 0.18.0), true for one in a line (0.17.4) and for none; an empty list gives no
//! entries. The cases that keep, drop and order engines are in integration/report_engines_tests.rs.

use super::report_engines::report_engines;
use engines::Availability;
use rules::Engine;

fn found(_: Engine) -> Availability {
    Availability::Available
}

#[test]
fn report_engines_tested_rows() {
    for (version, tested) in [(Some("0.18.0"), false), (Some("0.17.4"), true), (None, true)] {
        let input = engines::EngineVersion { engine: Engine::Ruff, version: version.map(str::to_owned) };
        let entries = report_engines(vec![input], &found);
        assert_eq!(entries.len(), 1, "{version:?}");
        assert_eq!(serde_json::to_value(&entries[0]).unwrap()["tested"], tested, "{version:?}");
    }
    assert_eq!(report_engines(vec![], &found), vec![]);
}
