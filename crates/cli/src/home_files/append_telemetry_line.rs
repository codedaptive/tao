use super::append_log;
use crate::refusal_overrides::RefusalOverrides;
use std::path::Path;

pub(crate) fn append_telemetry_line(
    files: &dyn ports::Files,
    home: Option<&Path>,
    root: &str,
    line: &str,
    log_bytes: u64,
    overrides: &RefusalOverrides,
) {
    append_log(
        files,
        home,
        &[".local", "state", "cctao", "telemetry"],
        &format!("{root}.jsonl"),
        line,
        log_bytes,
        overrides,
    );
}
