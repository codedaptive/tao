// codechi:test zit
//! Unit tests for telemetry_bytes.rs: files read, with and without an older file, and files not read.

use super::{Entry, LogFacts, Seen};
use super::telemetry_bytes::telemetry_bytes;
use std::path::PathBuf;

fn file(seen: Seen<LogFacts>) -> Entry<LogFacts> {
    Entry { path: PathBuf::from("/h/.local/state/cctao/telemetry/aaaa.jsonl"), seen }
}

fn read(bytes: u64, older: Seen<u64>) -> Entry<LogFacts> {
    file(Seen::Read(LogFacts { bytes, lines: 1, older, last: None }))
}

#[test]
fn telemetry_bytes_sums() {
    let rows: [(&str, Vec<Entry<LogFacts>>, u64); 5] = [
        ("no files", vec![], 0),
        ("one file, no older", vec![read(300, Seen::Missing)], 300),
        ("a file and its older", vec![read(1_572_864, Seen::Read(2048))], 1_574_912),
        ("an older not read adds 0", vec![read(100, Seen::NotRead("is a symbolic link".to_string()))], 100),
        (
            "files not read add 0",
            vec![read(10, Seen::Read(5)), file(Seen::NotRead("is a symbolic link".to_string())), file(Seen::Missing)],
            15,
        ),
    ];
    for (name, files, expected) in rows {
        assert_eq!(telemetry_bytes(&files), expected, "{name}");
    }
}
