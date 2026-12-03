//! `write_check_text`: `cctao check`'s text printed, opened by the tokens-saved line when it is due, and the savings.
//! No sibling unit test: it is covered through `run_check` by `run_check_savings_tests.rs`.

use super::char_count::char_count;
use crate::{savings_from, savings_line_on, tokens_saved_line, RuleCount, Savings};
use std::io::Write;
use std::path::Path;

/// Prints `body`, opened by the savings line when an engine run was counted and the switch under `home` is on (the
/// switch is read only then); the output characters are `body`'s. Returns the savings.
pub(crate) fn write_check_text(
    body: &str,
    counts: &[RuleCount],
    home: Option<&Path>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Savings {
    let savings = savings_from(counts, char_count(body));
    if savings.engine_runs >= 1 && savings_line_on(home, err) {
        let _ = writeln!(out, "{}", tokens_saved_line(&savings));
    }
    let _ = out.write_all(body.as_bytes());
    savings
}
