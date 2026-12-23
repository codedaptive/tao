use super::char_count::char_count;
use crate::{savings_from, tokens_saved_line, RuleCount, Savings};
use std::io::{self, Write};

pub(crate) fn write_check_text(body: &str, counts: &[RuleCount], line_on: bool, out: &mut dyn Write) -> io::Result<Savings> {
    let savings = savings_from(counts, char_count(body));
    if savings.engine_runs >= 1 && line_on {
        writeln!(out, "{}", tokens_saved_line(&savings))?;
    }
    out.write_all(body.as_bytes())?;
    Ok(savings)
}
