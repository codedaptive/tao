// codechi:test zut

use super::{Engine, Finding, Kind, RelPath, Severity};

fn literal(line: Option<u32>) -> Finding {
    Finding {
        rule: "r".to_string(),
        engine: Engine::Clippy,
        kind: Kind::Quality,
        severity: Severity::Error,
        owner: None,
        path: RelPath::new("a.rs"),
        line,
        col: None,
        what: "w".to_string(),
        fix: "f".to_string(),
        library: None,
        sample: None,
    }
}

#[test]
fn line_reads_back_as_stored() {
    for (line, expected) in [(Some(7), Some(7)), (Some(1), Some(1)), (None, None), (Some(0), Some(0))] {
        assert_eq!(literal(line).line(), expected, "line {line:?}");
    }
}
