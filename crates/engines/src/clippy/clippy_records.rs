use super::{build_error_lines, not_taken, read_record, Message, Record, Rejection};

pub(crate) fn clippy_records<'a>(stdout: &'a str, checks: &[&str]) -> Result<Vec<(&'a str, Record)>, Rejection> {
    let mut records = Vec::new();
    let mut finished = None;
    for line in stdout.split_inclusive('\n').filter(|line| !line.trim().is_empty()) {
        let record = read_record(line).ok_or(Rejection::Output("output is not JSON lines"))?;
        if record.reason == "build-finished" {
            finished = Some(record.success == Some(true));
        }
        if let Some(Message { code: Some(code), message, .. }) = &record.message {
            if let Some(check) = checks.iter().find(|check| not_taken(&code.code, message, check)) {
                return Err(Rejection::Check(format!("clippy did not take check `{check}` whole: {message}")));
            }
        }
        records.push((line, record));
    }
    match finished {
        Some(true) => Ok(records),
        Some(false) => Err(Rejection::FailedBuild(build_error_lines(records.iter().map(|(_, record)| record)))),
        None => Err(Rejection::Output("no build-finished record")),
    }
}
