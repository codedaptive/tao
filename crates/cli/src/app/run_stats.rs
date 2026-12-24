use super::json_controls::json_controls;
use super::stats_totals_of::stats_totals_of;
use super::StatsWorld;
use crate::args::{Since, StatsArgs};
use crate::output::{stats_json, stats_text};
use std::io::Write;

pub(crate) fn run_stats(args: &StatsArgs, world: &StatsWorld, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    super::report_to::report_to(out, err, |out, err| stats_body(args, world, out, err))
}

fn stats_body(args: &StatsArgs, world: &StatsWorld, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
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
        writeln!(out, "{}", json_controls(&stats_json(&totals)))
    } else {
        out.write_all(stats_text(&totals).as_bytes())
    };
    0
}
