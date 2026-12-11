//! `run_stats`: `cctao stats`, from the savings log under the home folder to its totals as text or JSON.

use super::stats_totals_of::stats_totals_of;
use super::StatsWorld;
use crate::args::{Since, StatsArgs};
use crate::output::{stats_json, stats_text};
use std::io::Write;

/// Sums `savings.jsonl.1` and `savings.jsonl` (read through `world.read_log` under `world.home`) from the period's
/// start: `n` days or hours before `world.now` (never before 0), or the date's 00:00 UTC. A log not there counts as
/// empty, so no home folder or no log gives zero totals. Lines that did not parse are counted on `err` in one line
/// when there are any. Prints `stats_text`, or under `--json` `stats_json` and a newline, and returns 0. Reads only:
/// nothing is written or recorded. Write errors are ignored, as in `run`.
pub(crate) fn run_stats(args: &StatsArgs, world: &StatsWorld, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let since = match args.since {
        Since::Days(n) => (world.now)().saturating_sub(n.saturating_mul(86_400)),
        Since::Hours(n) => (world.now)().saturating_sub(n.saturating_mul(3600)),
        Since::From(secs) => secs,
    };
    let home = (world.home)();
    let logs: Vec<String> =
        ["savings.jsonl.1", "savings.jsonl"].iter().filter_map(|name| (world.read_log)(home.as_deref(), name)).collect();
    let (totals, skipped) = stats_totals_of(&logs.iter().map(String::as_str).collect::<Vec<_>>(), since);
    if skipped > 0 {
        let _ = writeln!(err, "cctao: skipped {skipped} savings log line(s) that did not parse");
    }
    let _ = if args.json {
        writeln!(out, "{}", stats_json(&totals))
    } else {
        out.write_all(stats_text(&totals).as_bytes())
    };
    0
}
