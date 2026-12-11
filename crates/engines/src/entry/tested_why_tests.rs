//! Unit tests for tested_why.rs: listed, above, below, between, shorter and unreadable versions, with their verdicts and whys.

use super::{tested_why, Entry};
use crate::clippy::CLIPPY;
use crate::ruff::RUFF;

#[test]
fn tested_why_rows() {
    let cctao = env!("CARGO_PKG_VERSION");
    let untested = |name: &str, version: &str, lines: &str| {
        Some(format!(
            "{name} {version} is not a version cctao {cctao} was tested with ({lines}); install one of those, or a cctao \
             tested with {version}"
        ))
    };
    let ruff = Entry { lines: &["0.17"], ..RUFF };
    let clippy = Entry { lines: &["0.1.95"], ..CLIPPY };
    let two_part = Entry { lines: &["2.16"], ..RUFF };
    let two_lines = Entry { lines: &["1.2", "1.3"], ..RUFF };
    let separated_lines = Entry { lines: &["0.16", "0.18"], ..RUFF };
    let cases = [
        ("in the line", &ruff, Some("0.17"), None),
        ("a patch of it", &ruff, Some("0.17.4"), None),
        ("the line below", &ruff, Some("0.16.9"), untested("ruff", "0.16.9", "0.17")),
        ("the line above", &ruff, Some("0.18.0"), None),
        ("a longer minor", &ruff, Some("0.170.1"), None),
        ("a non-numeric part above", &ruff, Some("0.18.0-dev"), untested("ruff", "0.18.0-dev", "0.17")),
        ("fewer parts than the line", &ruff, Some("0"), untested("ruff", "0", "0.17")),
        ("unreadable", &ruff, None, Some("cannot read ruff's version, so cctao cannot tell it was tested".to_string())),
        ("clippy's line", &clippy, Some("0.1.95"), None),
        ("clippy's patch below", &clippy, Some("0.1.94"), untested("clippy", "0.1.94", "0.1.95")),
        ("clippy's patch above", &clippy, Some("0.1.96"), None),
        ("two parts on a two-part line", &two_part, Some("2.16"), None),
        ("two lines, the second", &two_lines, Some("1.3.7"), None),
        ("above both lines", &two_lines, Some("1.4.0"), None),
        ("between two lines", &separated_lines, Some("0.17.0"), untested("ruff", "0.17.0", "0.16, 0.18")),
    ];
    let mut wrong = Vec::new();
    for (name, entry, version, expected) in cases {
        let got = tested_why(entry, version);
        if got != expected {
            wrong.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
