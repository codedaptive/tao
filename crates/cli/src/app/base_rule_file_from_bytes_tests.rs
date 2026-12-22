// codechi:test rit
//! Unit tests for base_rule_file_from_bytes.rs: the bytes git gave for the base's rule file, as literals, read as a rule file,
//! refused as not UTF-8, or their problems labelled `<path> (at <rev>)`.

use super::base_error::BaseError;
use super::base_rule_file_from_bytes::base_rule_file_from_bytes;
use crate::UsageError;
use rules::Problem;
use std::path::{Path, PathBuf};

const ONE_RULE: &str = r#"version = 1
[[rule]]
id = "at-base"
engine = "clippy"
check = "clippy::all"
fix = "Do what clippy says."
"#;

/// A problem's `what` with toml's own words after `TOML syntax error` cut off: those words are the toml crate's.
fn without_toml_words(problem: Problem) -> Problem {
    match problem.what.split_once(": ") {
        Some(("TOML syntax error", _)) => Problem { what: "TOML syntax error".to_string(), ..problem },
        _ => problem,
    }
}

#[test]
fn base_rule_file_from_bytes_reads_refuses_or_labels_the_problems() {
    let label = || PathBuf::from("/repo/tao.toml (at v1)");
    let rows: [(&str, Vec<u8>, Result<Vec<&str>, BaseError>); 4] = [
        ("UTF-8 that parses", ONE_RULE.as_bytes().to_vec(), Ok(vec!["at-base"])),
        (
            "not UTF-8",
            vec![b'v', 0xff, 0xfe],
            Err(BaseError::Usage(UsageError {
                what: "tao.toml at base 'v1' is not UTF-8 text".to_string(),
                fix: "Pass a --base whose tao.toml is UTF-8 text, or leave --base out.".to_string(),
            })),
        ),
        (
            "not TOML",
            b"version = 1\nid = = 3\n".to_vec(),
            Err(BaseError::Problems(
                label(),
                vec![Problem {
                    line: 2,
                    col: 6,
                    what: "TOML syntax error".to_string(),
                    fix: "Correct the TOML syntax at this position.".to_string(),
                }],
            )),
        ),
        (
            "TOML that fails the rule-file check",
            b"version = 2\n".to_vec(),
            Err(BaseError::Problems(
                label(),
                vec![Problem {
                    line: 1,
                    col: 11,
                    what: "`version` must be 1, not 2".to_string(),
                    fix: "Write `version = 1`.".to_string(),
                }],
            )),
        ),
    ];
    for (name, bytes, expected) in rows {
        let found = base_rule_file_from_bytes(bytes, Path::new("/repo/tao.toml"), "v1", Path::new("/repo"), "--base");
        let found = match found {
            Ok(rf) => {
                assert_eq!(rf.folder, Path::new("/repo"), "{name}");
                Ok(rf.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>().join(","))
            }
            Err(BaseError::Problems(label, problems)) => {
                Err(BaseError::Problems(label, problems.into_iter().map(without_toml_words).collect()))
            }
            Err(usage) => Err(usage),
        };
        assert_eq!(found, expected.map(|ids| ids.join(",")), "{name}");
    }
}
