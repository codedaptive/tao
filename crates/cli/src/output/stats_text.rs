//! `stats_text`: what `cctao stats` prints as text.

use super::stats_method::STATS_METHOD;
use super::{thousands, StatsTotals};

/// One line per repository in `totals`' order, `<folder>  <checks> checks  ≈ <saved> tokens saved`, then the same
/// for `total`, then `STATS_METHOD`; each line ends in a newline, and the numbers carry thousands commas.
pub(crate) fn stats_text(totals: &StatsTotals) -> String {
    let mut text = String::new();
    let rows = totals.repositories.iter().map(|r| (r.folder.as_str(), r.checks, r.tokens_saved));
    for (name, checks, saved) in rows.chain([("total", totals.checks, totals.tokens_saved)]) {
        text.push_str(&format!("{name}  {} checks  ≈ {} tokens saved\n", thousands(checks), thousands(saved)));
    }
    text.push_str(STATS_METHOD);
    text.push('\n');
    text
}
