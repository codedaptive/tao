// codechi:test zut
use super::report_engines::report_engines;
use engines::Availability;
use rules::Engine;

fn named(engine: Engine, version: Option<&str>) -> engines::EngineVersion {
    engines::EngineVersion { engine, version: version.map(str::to_string) }
}

fn entry(engine: Engine, version: Option<&str>) -> report::EngineVersion {
    report::EngineVersion::new(engine, version.map(str::to_string))
}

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

#[test]
fn an_engine_not_found_here_is_left_out() {
    let absent_swiftlint = |engine: Engine| match engine {
        Engine::SwiftLint => Availability::NotAvailable { why: "swiftlint not found on PATH".to_string() },
        _ => Availability::Available,
    };
    let mapped =
        report_engines(vec![named(Engine::SwiftLint, None), named(Engine::Ruff, Some("0.17.4"))], &absent_swiftlint);
    assert_eq!(mapped, vec![entry(Engine::Ruff, Some("0.17.4"))]);
}

#[test]
fn tessera_is_left_out_even_when_found_as_it_has_no_version_probe() {
    let mapped = report_engines(vec![named(Engine::Tessera, None), named(Engine::Clippy, Some("0.1.83"))], &found);
    assert_eq!(mapped, vec![entry(Engine::Clippy, Some("0.1.83")).with_tested(false)]);
}

#[test]
fn the_first_use_order_is_kept() {
    let mapped = report_engines(
        vec![
            named(Engine::SwiftLint, Some("0.57.0")),
            named(Engine::AstGrep, None),
            named(Engine::Ruff, Some("0.17.4")),
            named(Engine::Clippy, Some("0.1.83")),
        ],
        &found,
    );
    assert_eq!(
        mapped,
        vec![
            entry(Engine::SwiftLint, Some("0.57.0")).with_tested(false),
            entry(Engine::AstGrep, None).with_tested(false),
            entry(Engine::Ruff, Some("0.17.4")),
            entry(Engine::Clippy, Some("0.1.83")).with_tested(false),
        ]
    );
}
