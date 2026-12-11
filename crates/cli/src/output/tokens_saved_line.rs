//! `tokens_saved_line`: the savings line that opens cctao check's text output when the line is on.

use super::{thousands, Savings};

/// The line, without a newline: `[cctao] tokens saved ≈ N (P%) — this output ≈ X tok vs the raw output of K
/// engine run(s) ≈ B tok (estimate)`, a plain output string that asks the agent for nothing; N, X, K and B carry
/// thousands commas, P is plain.
pub fn tokens_saved_line(savings: &Savings) -> String {
    format!(
        "[cctao] tokens saved ≈ {} ({}%) — this output ≈ {} tok vs the raw output of {} engine run(s) ≈ {} tok \
         (estimate)",
        thousands(savings.tokens_saved),
        savings.percent,
        thousands(savings.output_tokens),
        thousands(savings.engine_runs),
        thousands(savings.baseline_tokens),
    )
}
