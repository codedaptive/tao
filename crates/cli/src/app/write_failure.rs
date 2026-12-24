use super::json_controls::json_controls;
use super::write_usage_error::write_usage_error;
use crate::UsageError;
use serde_json::json;
use std::io::Write;

pub(crate) fn write_failure(e: &UsageError, json: bool, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    write_usage_error(err, e);
    if json {
        let _ = writeln!(out, "{}", json_controls(&json!({"error": e.what, "exit": 2, "next": e.fix}).to_string()));
    }
    2
}
