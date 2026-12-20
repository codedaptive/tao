use crate::printed_start::printed_start;
use crate::types::ParseError;
use procio::Output;

pub(crate) fn check_exit(out: &Output) -> Result<(), ParseError> {
    let exit = match out.code {
        Some(0 | 2 | 3) => return Ok(()),
        Some(code) => format!("exited {code}"),
        None => "was stopped by a signal".to_string(),
    };
    Err(ParseError { why: format!("dart analyze {exit}, not 0, 2 or 3: {}", printed_start(out)) })
}
