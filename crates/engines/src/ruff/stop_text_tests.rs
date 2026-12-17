// codechi:test zut
use super::stop_text::stop_text;
use crate::types::Stop;

#[test]
fn stop_text_reports_the_reason() {
    for (name, stop, expected) in [
        ("failed", Stop::Failed { code: None, stderr: "disk full".into() }, "disk full"),
        ("not on path", Stop::NotOnPath { program: "ruff".into() }, "ruff not found on PATH"),
    ] {
        assert_eq!(stop_text(stop), expected, "{name}");
    }
}
