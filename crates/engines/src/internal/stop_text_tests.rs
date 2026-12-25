// codechi:test zut
use crate::stop_text::stop_text;
use crate::types::Stop;

#[test]
fn stop_text_reports_the_reason() {
    for (name, stop, expected) in [
        ("failed", Stop::Failed { code: None, stderr: "disk full".into() }, "disk full"),
        (
            "failed build",
            Stop::FailedBuild { code: Some(101), stderr: "could not compile".into(), errors: vec!["error[E0425]".into()] },
            "could not compile",
        ),
        ("not on path", Stop::NotOnPath { program: "ruff".into() }, "ruff not found on PATH"),
        ("not available", Stop::NotAvailable { why: "missing settings".into() }, "missing settings"),
        ("no files", Stop::NoFiles { why: "no Python sources".into() }, "no Python sources"),
        ("no cargo project", Stop::NoCargoProject { why: "missing Cargo.toml".into() }, "missing Cargo.toml"),
        ("unknown check", Stop::UnknownCheck { said: "unknown Z99".into() }, "unknown Z99"),
        ("not listed", Stop::NotListed { said: "F401 absent".into() }, "F401 absent"),
    ] {
        assert_eq!(stop_text(stop), expected, "{name}");
    }
}
