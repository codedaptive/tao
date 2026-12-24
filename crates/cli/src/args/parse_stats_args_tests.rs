// codechi:test zut
use super::parse_stats_args::parse_stats_args;
use super::{Since, StatsArgs, UsageError};

const SINCE_FIX: &str = "Give --since <n>d, <n>h or YYYY-MM-DD, for example --since 7d.";

fn bad(what: &str, fix: &str) -> Result<StatsArgs, UsageError> {
    Err(UsageError { what: what.to_string(), fix: fix.to_string() })
}

fn ok(since: Since, json: bool) -> Result<StatsArgs, UsageError> {
    Ok(StatsArgs { since, json })
}

#[test]
fn parse_stats_args_reads_the_period_and_json() {
    let rows: Vec<(&str, &[&str], Result<StatsArgs, UsageError>)> = vec![
        ("nothing is 7 days as text", &[], ok(Since::Days(7), false)),
        ("days", &["--since", "3d"], ok(Since::Days(3), false)),
        ("hours", &["--since", "12h"], ok(Since::Hours(12), false)),
        ("zero days is from now", &["--since", "0d"], ok(Since::Days(0), false)),
        ("zero hours is from now", &["--since", "0h"], ok(Since::Hours(0), false)),
        ("a date is its 00:00 UTC", &["--since", "2026-12-01"], ok(Since::From(1_796_083_200), false)),
        ("a leap day", &["--since", "2024-02-29"], ok(Since::From(1_709_164_800), false)),
        ("json alone", &["--json"], ok(Since::Days(7), true)),
        ("since then json", &["--since", "12h", "--json"], ok(Since::Hours(12), true)),
        ("json then since", &["--json", "--since", "3d"], ok(Since::Days(3), true)),
        ("weeks", &["--since", "7w"], bad("bad --since '7w'", SINCE_FIX)),
        ("no number", &["--since", "d"], bad("bad --since 'd'", SINCE_FIX)),
        ("a plus sign", &["--since", "+7d"], bad("bad --since '+7d'", SINCE_FIX)),
        ("no unit", &["--since", "7"], bad("bad --since '7'", SINCE_FIX)),
        ("too many days for seconds", &["--since", "213503982334602d"], bad("bad --since '213503982334602d'", SINCE_FIX)),
        (
            "hour count exceeds u64",
            &["--since", "99999999999999999999h"],
            bad("bad --since '99999999999999999999h'", SINCE_FIX),
        ),
        (
            "too many hours for seconds",
            &["--since", "18446744073709551615h"],
            bad("bad --since '18446744073709551615h'", SINCE_FIX),
        ),
        ("a date that does not exist", &["--since", "2026-02-30"], bad("bad --since '2026-02-30'", SINCE_FIX)),
        ("a date with a time", &["--since", "2026-12-01T00:00:00Z"], bad("bad --since '2026-12-01T00:00:00Z'", SINCE_FIX)),
        ("since last", &["--since"], bad("--since needs a period", SINCE_FIX)),
        ("since then a flag", &["--since", "--json"], bad("--since needs a period", SINCE_FIX)),
        (
            "an unknown argument",
            &["--days", "7"],
            bad("unknown argument '--days' for cctao stats", "Run cctao stats [--since <period>] [--json]."),
        ),
        (
            "a word after json",
            &["--json", "all"],
            bad("unknown argument 'all' for cctao stats", "Run cctao stats [--since <period>] [--json]."),
        ),
    ];
    for (case, args, expected) in rows {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        assert_eq!(parse_stats_args(&args), expected, "{case}");
    }
}
