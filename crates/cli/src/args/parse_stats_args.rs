//! `parse_stats_args`: the arguments after `cctao stats`.

use super::{Since, StatsArgs, UsageError};
use crate::rfc3339_secs::rfc3339_secs;

/// The forms `--since` takes, named in each of its usage errors.
const SINCE_FIX: &str = "Give --since <n>d, <n>h or YYYY-MM-DD, for example --since 7d.";

/// `--since <period>` and `--json`, in any order; `Since::Days(7)` and text when not given. A period is `<n>d` or
/// `<n>h` (ASCII digits, the seconds it spans fitting a u64) or a date `YYYY-MM-DD` that exists, from 00:00 UTC.
/// `--since` with nothing after it, or with a flag next (values never start with `-`, as in `flag_value`), needs a
/// period. A flag given twice is left to `parse_args`.
pub(super) fn parse_stats_args(args: &[String]) -> Result<StatsArgs, UsageError> {
    let mut parsed = StatsArgs { since: Since::Days(7), json: false };
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--json" => parsed.json = true,
            "--since" => {
                let value = rest.next().filter(|value| !value.starts_with('-')).ok_or_else(|| UsageError {
                    what: "--since needs a period".to_string(),
                    fix: SINCE_FIX.to_string(),
                })?;
                parsed.since = since(value).ok_or_else(|| UsageError {
                    what: format!("bad --since '{value}'"),
                    fix: SINCE_FIX.to_string(),
                })?;
            }
            other => {
                return Err(UsageError {
                    what: format!("unknown argument '{other}' for cctao stats"),
                    fix: "Run cctao stats [--since <period>] [--json].".to_string(),
                })
            }
        }
    }
    Ok(parsed)
}

/// The period `value` names, or None when it is none of the forms.
fn since(value: &str) -> Option<Since> {
    if let Some(days) = value.strip_suffix('d') {
        return count(days, 86_400).map(Since::Days);
    }
    if let Some(hours) = value.strip_suffix('h') {
        return count(hours, 3600).map(Since::Hours);
    }
    rfc3339_secs(&format!("{value}T00:00:00Z")).map(Since::From)
}

/// The number `digits` spells when it is one or more ASCII digits and that many `unit` seconds fit a u64.
fn count(digits: &str, unit: u64) -> Option<u64> {
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u64>().ok().filter(|n| n.checked_mul(unit).is_some())
}
