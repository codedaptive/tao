// codechi:test zit
use super::write_newer_warnings::write_newer_warnings;
use report::EngineVersion;
use rules::Engine;

#[test]
fn write_newer_warnings_rows() {
    let ruff = concat!("cctao: warning: ruff 0.18.0 is newer than cctao ", env!("CARGO_PKG_VERSION"),
        " was tested with (0.17); its findings may differ\n");
    let clippy = concat!("cctao: warning: clippy 0.1.96 is newer than cctao ", env!("CARGO_PKG_VERSION"),
        " was tested with (0.1.95); its findings may differ\n");
    let entry = |engine, version: Option<&str>| EngineVersion::new(engine, version.map(str::to_owned));
    let rows = [
        ("duplicate", vec![entry(Engine::Ruff, Some("0.18.0")), entry(Engine::Ruff, Some("0.18.0"))], ruff.to_owned()),
        ("tested", vec![entry(Engine::Ruff, Some("0.17.4"))], String::new()),
        ("newer", vec![entry(Engine::Ruff, Some("0.18.0"))], ruff.to_owned()),
        ("older", vec![entry(Engine::Ruff, Some("0.16.0"))], concat!(
            "cctao: warning: ruff 0.16.0 is older than cctao ", env!("CARGO_PKG_VERSION"),
            " was tested with (0.17); its findings may differ\n").to_owned()),
        ("unreadable", vec![entry(Engine::Ruff, None)],
            "cctao: warning: cannot read ruff's version; its findings may differ\n".to_owned()),
        ("no probe", vec![entry(Engine::Tessera, None)], String::new()),
        ("first seen order", vec![entry(Engine::Clippy, Some("0.1.96")), entry(Engine::Ruff, Some("0.18.0"))], format!("{clippy}{ruff}")),
    ];
    for (name, entries, expected) in rows {
        let mut err = Vec::new();
        write_newer_warnings(&entries, &mut err);
        assert_eq!(String::from_utf8(err).unwrap(), expected, "{name}");
    }
}
