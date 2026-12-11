//! `stats_totals_of`: the savings log's lines summed per repository and in total, over a period.

use crate::output::{RepositoryTotal, StatsTotals};
use crate::rfc3339_secs::rfc3339_secs;
use serde_json::Value;
use std::collections::BTreeMap;

/// The totals of every line in `logs` whose time is `since` or later, and the count of lines skipped. A blank line is
/// ignored; any other line is used when it is a JSON object with `time` (as `rfc3339_secs` reads it), `folder` (a
/// string), `output_tokens` and `baseline_tokens` (unsigned integers), and skipped otherwise. Per folder each line kept
/// adds one check and `baseline_tokens - output_tokens`, never below 0, to the tokens saved. Repositories come most
/// saved first, ties by folder ascending; sums of tokens saved stop at u64::MAX rather than wrap.
pub(crate) fn stats_totals_of(logs: &[&str], since: u64) -> (StatsTotals, usize) {
    let mut folders: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    let mut skipped = 0;
    for line in logs.iter().flat_map(|log| log.lines()).filter(|line| !line.trim().is_empty()) {
        let Some((time, folder, saved)) = parsed(line) else {
            skipped += 1;
            continue;
        };
        if time >= since {
            let (checks, total) = folders.entry(folder).or_default();
            *checks += 1;
            *total = total.saturating_add(saved);
        }
    }
    let mut repositories: Vec<RepositoryTotal> = folders
        .into_iter()
        .map(|(folder, (checks, tokens_saved))| RepositoryTotal { folder, checks, tokens_saved })
        .collect();
    repositories.sort_by(|a, b| b.tokens_saved.cmp(&a.tokens_saved));
    let checks = repositories.iter().map(|r| r.checks).sum();
    let tokens_saved = repositories.iter().fold(0u64, |sum, r| sum.saturating_add(r.tokens_saved));
    (StatsTotals { since, repositories, checks, tokens_saved }, skipped)
}

/// A log line's time, folder and tokens saved, or None when it lacks one of the four fields or one is of the wrong
/// kind.
fn parsed(line: &str) -> Option<(u64, String, u64)> {
    let value: Value = serde_json::from_str(line).ok()?;
    let time = rfc3339_secs(value.get("time")?.as_str()?)?;
    let folder = value.get("folder")?.as_str()?.to_string();
    let output = value.get("output_tokens")?.as_u64()?;
    let baseline = value.get("baseline_tokens")?.as_u64()?;
    Some((time, folder, baseline.saturating_sub(output)))
}
