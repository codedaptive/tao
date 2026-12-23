use super::append_log;
use std::path::Path;

pub fn append_savings_log(files: &dyn ports::Files, home: Option<&Path>, line: &str, log_bytes: u64) {
    append_log(files, home, &[".local", "state", "cctao"], "savings.jsonl", line, log_bytes);
}
