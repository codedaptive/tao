use crate::types::{ParseError, Stop};
use ports::Output;

pub(crate) fn parse_failed(out: &Output, err: ParseError) -> Stop {
    let stderr = if out.stderr.is_empty() { err.why } else { String::from_utf8_lossy(&out.stderr).into_owned() };
    Stop::Failed { code: out.code, stderr }
}
