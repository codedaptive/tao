// codechi:test zit
use super::report_engines::report_engines;
use engines::Availability;
use rules::Engine;

fn found(_: Engine) -> Availability {
    Availability::Available
}

#[test]
fn report_engines_tested_rows() {
    for (version, tested) in [
        (Some("0.18.0"), false),
        (Some("0.16.0"), false),
        (Some("0.17.4"), true),
        (None, false),
    ] {
        let input = engines::EngineVersion { engine: Engine::Ruff, version: version.map(str::to_owned) };
        let entries = report_engines(vec![input], &found);
        assert_eq!(entries.len(), 1, "{version:?}");
        assert_eq!(serde_json::to_value(&entries[0]).unwrap()["tested"], tested, "{version:?}");
    }
    assert_eq!(report_engines(vec![], &found), vec![]);
}
