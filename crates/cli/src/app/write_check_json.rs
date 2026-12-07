//! `write_check_json`: `cctao check --json`'s object printed with `saved` added, and the savings it counts.
//! No sibling unit test: it is covered through `run_check` by `run_check_savings_tests.rs`.

use super::char_count::char_count;
use crate::{saved_json, savings_from, RuleCount, Savings};
use serde_json::Value;
use std::io::Write;

/// Prints `object` on one line with `saved` added, its output characters counted on the object as printed without
/// `saved` and without the newline; returns the savings. The user's `savings_line` changes nothing here.
pub(crate) fn write_check_json(mut object: Value, counts: &[RuleCount], out: &mut dyn Write) -> Savings {
    let savings = savings_from(counts, char_count(&object.to_string()));
    if let Value::Object(map) = &mut object {
        map.insert("saved".to_string(), saved_json(counts, &savings));
    }
    let _ = writeln!(out, "{object}");
    savings
}
