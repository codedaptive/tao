// codechi:test zut
use super::failing_out::FailingOut;
use super::run_stats::run_stats;
use super::StatsWorld;
use crate::args::{Since, StatsArgs};

#[test]
fn run_stats_reports_output_failures() {
    let world = StatsWorld { home: &|| None, now: &|| 0, read_log: &|_, _| None };
    for (case, json, limit, code, error) in [
        ("text fails", false, 0, 2, "cctao: cannot write the report: disk full\n"),
        ("json fails", true, 0, 2, "cctao: cannot write the report: disk full\n"),
        ("text works", false, 4096, 0, ""),
        ("json works", true, 4096, 0, ""),
    ] {
        let mut out = FailingOut::after(limit);
        let mut err = Vec::new();
        assert_eq!(run_stats(&StatsArgs { since: Since::From(0), json }, &world, &mut out, &mut err), code, "{case}");
        assert_eq!(err, error.as_bytes(), "{case}");
        assert_eq!(out.written.is_empty(), limit == 0, "{case}");
    }
}
