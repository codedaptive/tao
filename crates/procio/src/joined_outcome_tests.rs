// codechi:test zut
use crate::joined_outcome::joined_outcome;
use std::io::{self, ErrorKind};

#[test]
fn joined_outcome_cases() {
    let rows: [(&str, std::thread::Result<io::Result<i32>>, Result<i32, (Option<ErrorKind>, &str)>); 3] = [
        ("success", Ok(Ok(5)), Ok(5)),
        ("pipe error", Ok(Err(io::Error::new(ErrorKind::WriteZero, "pipe write failed"))), Err((Some(ErrorKind::WriteZero), "pipe write failed"))),
        ("panic", Err(Box::new(())), Err((None, "a pipe thread panicked"))),
    ];
    let mut failed = Vec::new();
    for (name, joined, expected) in rows {
        let result = joined_outcome(joined).map_err(|error| (error.kind(), error.to_string()));
        let matches = match (result, expected) {
            (Ok(actual), Ok(want)) => actual == want,
            (Err((kind, message)), Err((want_kind, want_message))) => {
                want_kind.is_none_or(|want| kind == want) && message == want_message
            }
            _ => false,
        };
        if !matches {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
