// codechi:test zut
use crate::listing_scoped::listing_scoped;
use crate::ProbeMemo;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

#[test]
fn listing_scoped_cases() {
    let held = HashMap::from([(PathBuf::from("/top"), vec![PathBuf::from("src/a.js")])]);
    let rows = [("no listing before", None), ("a listing before", Some(held))];
    let mut failed = Vec::new();
    for (label, before) in rows {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let memo = ProbeMemo { listed: Mutex::new(before), ..Default::default() };
            let value = listing_scoped(&memo, || {
                assert_eq!(*memo.listed.lock().unwrap(), Some(HashMap::new()), "{label}");
                7
            });
            assert_eq!(value, 7, "{label}");
            assert_eq!(*memo.listed.lock().unwrap(), None, "{label}");
        }));
        if result.is_err() {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
