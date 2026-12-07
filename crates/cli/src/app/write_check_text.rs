//! `write_check_text`: `cctao check`'s text printed, opened by the tokens-saved line when it is due, and the savings.
//! No sibling unit test: it is covered through `run_check` by `run_check_savings_tests.rs`.

use super::char_count::char_count;
use crate::{savings_from, tokens_saved_line, RuleCount, Savings};
use std::io::Write;

/// Prints `body`, opened by the savings line when an engine run was counted and `savings_line` (the user's config)
/// is on; the output characters are `body`'s. Returns the savings.
pub(crate) fn write_check_text(body: &str, counts: &[RuleCount], savings_line: bool, out: &mut dyn Write) -> Savings {
    let savings = savings_from(counts, char_count(body));
    if savings.engine_runs >= 1 && savings_line {
        let _ = writeln!(out, "{}", tokens_saved_line(&savings));
    }
    let _ = out.write_all(body.as_bytes());
    savings
}
