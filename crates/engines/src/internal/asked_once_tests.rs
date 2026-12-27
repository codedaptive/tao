// codechi:test zut
use super::asked_once::asked_once;
use crate::types::Stop;
use std::cell::Cell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[test]
fn asked_once_asks_once_per_top() {
    for (name, answer, expected) in [
        ("ok", Ok(vec![PathBuf::from("a")]), Ok(vec![PathBuf::from("a")])),
        ("err", Err(Stop::Failed { code: Some(128), stderr: "bad".into() }),
            Err(Stop::Failed { code: Some(128), stderr: "bad".into() })),
    ] {
        let memo = Mutex::new(HashMap::new());
        let calls = Cell::new(0);
        for call in 0..2 {
            assert_eq!(asked_once(&memo, Path::new("/r"), || {
                calls.set(calls.get() + 1);
                answer.clone()
            }), expected, "{name}: call {call}");
        }
        assert_eq!(calls.get(), 1, "{name}: repeated top");
        assert_eq!(asked_once(&memo, Path::new("/s"), || {
            calls.set(calls.get() + 1);
            Ok(vec![PathBuf::from("b")])
        }), Ok(vec![PathBuf::from("b")]), "{name}: second top");
        assert_eq!(calls.get(), 2, "{name}: second top");
    }
}
