// codechi:test zut

use super::parse_cargo_audit;
use crate::types::{Hit, ParseError};
use procio::Output;
use rules::RelPath;
use std::path::Path;

const VULNERABLE: &[u8] = include_bytes!("fixtures/vulnerable.json");
const UNMAINTAINED: &[u8] = include_bytes!("fixtures/unmaintained.json");
const CLEAN: &[u8] = include_bytes!("fixtures/clean.json");
const IGNORED: &[u8] = include_bytes!("fixtures/ignored.json");

#[test]
fn parse_cargo_audit_cases() {
    let lock_hit = |what: &str| Hit { path: RelPath::new("Cargo.lock"), line: None, col: None, what: what.to_string() };
    let hit = |what: &str| Ok(vec![lock_hit(what)]);
    let smallvec = hit("RUSTSEC-2021-0003: smallvec 1.6.0: Buffer overflow in SmallVec::insert_many; upgrade to >=0.6.14, <1.0.0 or >=1.6.1");
    let ansi_term = hit("RUSTSEC-2021-0139: ansi_term 0.12.1: ansi_term is Unmaintained; no patched version");
    let why = |why: &str| Err(ParseError { why: why.to_string() });
    let mut report: serde_json::Value = serde_json::from_slice(VULNERABLE).unwrap();
    report["vulnerabilities"]["list"][0].as_object_mut().unwrap().remove("versions");
    let no_versions = serde_json::to_vec(&report).unwrap();
    report["vulnerabilities"]["list"][0]["advisory"] = serde_json::Value::Null;
    let no_advisory = serde_json::to_vec(&report).unwrap();
    let mixed = br#"{
        "settings":{"target_arch":[],"target_os":[],"ignore":[],"informational_warnings":["unmaintained","unsound","notice"]},
        "vulnerabilities":{"list":[{"advisory":{"id":"V","title":"vulnerable"},"package":{"name":"x","version":"1"}}]},
        "warnings":{
            "unsound":[{"advisory":{"id":"A","title":"unsound"},"package":{"name":"y","version":"2"}}],
            "notice":[{"advisory":{"id":"B","title":"notice"},"package":{"name":"z","version":"3"}}]
        }
    }"#;
    let rows: [(&str, i32, &[u8], &[u8], &str, Result<Vec<Hit>, ParseError>); 15] = [
        ("vulnerability then warnings in key order", 1, mixed, b"", "all", Ok([
            "V: x 1: vulnerable; no patched version",
            "B: z 3: notice; no patched version",
            "A: y 2: unsound; no patched version",
        ].map(lock_hit).to_vec())),
        ("null advisory", 1, &no_advisory, b"", "all", Ok(vec![])),
        ("missing versions", 1, &no_versions, b"", "all", hit(
            "RUSTSEC-2021-0003: smallvec 1.6.0: Buffer overflow in SmallVec::insert_many; no patched version",
        )),
        ("missing settings in key order", 0, br#"{"settings":{},"vulnerabilities":{"list":[]},"warnings":{}}"#, b"", "all", why(
            "cargo-audit applied an audit.toml cctao was not given (ignore = null, informational_warnings = null, target_arch = null, target_os = null); the rule file is the only home for an exception, so cctao reads no findings under it",
        )),
        ("vulnerable by id", 1, VULNERABLE, b"", "RUSTSEC-2021-0003", smallvec.clone()),
        ("vulnerable by kind", 1, VULNERABLE, b"", "vulnerability", smallvec.clone()),
        ("vulnerable by all", 1, VULNERABLE, b"", "all", smallvec),
        ("vulnerable under another kind", 1, VULNERABLE, b"", "unmaintained", Ok(vec![])),
        ("unmaintained by kind", 0, UNMAINTAINED, b"", "unmaintained", ansi_term.clone()),
        ("unmaintained by id", 0, UNMAINTAINED, b"", "RUSTSEC-2021-0139", ansi_term),
        ("a kind that matches nothing", 0, UNMAINTAINED, b"", "unsound", Ok(vec![])),
        ("clean", 0, CLEAN, b"", "all", Ok(vec![])),
        ("an audit.toml ignoring an advisory", 0, IGNORED, b"", "all", why(
            "cargo-audit applied an audit.toml cctao was not given (ignore = [\"RUSTSEC-2021-0003\"]); the rule file is the only home for an exception, so cctao reads no findings under it",
        )),
        ("no database", 1, b"", b"error: error loading advisory database: I/O operation failed\n", "all", why(
            "cargo-audit printed no JSON report: error: error loading advisory database: I/O operation failed\n",
        )),
        ("text on stdout", 0, b"Fetching advisory database\n", b"", "all", why("cargo-audit printed no JSON report: Fetching advisory database\n")),
    ];
    for (label, code, stdout, stderr, check, expected) in rows {
        let out = Output { code: Some(code), stdout: stdout.to_vec(), stderr: stderr.to_vec() };
        let folder = Path::new(crate::fake_top::FAKE_TOP);
        assert_eq!(parse_cargo_audit(&out, check, folder, folder), expected, "{label}");
    }
}
