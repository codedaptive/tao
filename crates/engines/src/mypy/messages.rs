use super::{Message, read_message};
use crate::printed_start::printed_start;
use crate::types::ParseError;
use procio::Output;

pub(crate) fn messages<'a>(out: &Output, stdout: &'a str, checks: &[&str]) -> Result<Vec<(&'a str, Message)>, ParseError> {
    if let Some(err) = checks.iter().find_map(|check| blocking(out, check)) {
        return Err(err);
    }
    stdout
        .split_inclusive('\n')
        .filter(|line| !line.trim().is_empty())
        .map(|line| read_message(line).map(|message| (line, message)))
        .collect::<Result<_, _>>()
        .map_err(|_| ParseError { why: format!("mypy printed no JSON findings: {}", printed_start(out)) })
}

fn blocking(out: &Output, check: &str) -> Option<ParseError> {
    if out.code != Some(2) {
        return None;
    }
    let errors: Vec<Message> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| read_message(line).ok())
        .filter(|message| message.severity == "error")
        .collect();
    let syntax_only = !errors.is_empty() && errors.iter().all(|message| message.code.as_deref() == Some("syntax"));
    if check == "syntax" && syntax_only {
        return None;
    }
    let first = errors.first().map_or_else(
        || printed_start(out),
        |message| format!("{}:{}: {}", message.file, message.line, message.message),
    );
    Some(ParseError { why: format!("mypy stopped at a blocking error, so it checked nothing for `{check}`: {first}") })
}
