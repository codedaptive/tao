// codechi:test rit
//! Unit tests for runs_apart.rs: rules written by hand, parsed from in-memory text.

use crate::runs_apart::runs_apart;
use rules::RuleFile;
use std::path::Path;

#[test]
fn runs_apart_cases() {
    let cases = [
        ("pylint", "R0801", true),
        ("pylint", "duplicate-code", true),
        ("pylint", "R0401", true),
        ("pylint", "cyclic-import", true),
        ("pylint", "C0114", false),
        ("ruff", "E711", false),
    ];
    for (engine, check, expected) in cases {
        let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"{engine}\"\ncheck = \"{check}\"\nfix = \"f\"\n");
        let rule = RuleFile::parse(&text, Path::new(".")).unwrap().rules.remove(0);
        assert_eq!(runs_apart(&rule), expected, "{engine} {check}");
    }
}
