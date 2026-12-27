use super::append_log;
use crate::refusal_overrides::RefusalOverrides;
use std::path::Path;

pub fn append_savings_log(
    files: &dyn ports::Files,
    home: Option<&Path>,
    line: &str,
    log_bytes: u64,
    overrides: &RefusalOverrides,
) {
    append_log(files, home, &[".local", "state", "cctao"], "savings.jsonl", line, log_bytes, overrides);
}
