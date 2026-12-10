//! `stats_json`: what `cctao stats --json` prints, as one JSON object.

use super::stats_method::STATS_METHOD;
use super::StatsTotals;
use crate::home_files::utc_rfc3339;
use serde_json::Value;

/// `{"since","repositories":[{"folder","checks","tokens_saved"}],"total":{"checks","tokens_saved"},"estimate":true,
/// "method"}` on one line with no newline, keys in that order (written by hand, as serde_json's map sorts its keys):
/// `since` as `utc_rfc3339`, numbers as plain integers, strings JSON-escaped by serde_json's `Value`.
pub(crate) fn stats_json(totals: &StatsTotals) -> String {
    let repositories: Vec<String> = totals
        .repositories
        .iter()
        .map(|r| {
            let folder = Value::from(r.folder.as_str());
            format!(r#"{{"folder":{folder},"checks":{},"tokens_saved":{}}}"#, r.checks, r.tokens_saved)
        })
        .collect();
    format!(
        r#"{{"since":{},"repositories":[{}],"total":{{"checks":{},"tokens_saved":{}}},"estimate":true,"method":{}}}"#,
        Value::from(utc_rfc3339(totals.since)),
        repositories.join(","),
        totals.checks,
        totals.tokens_saved,
        Value::from(STATS_METHOD)
    )
}
