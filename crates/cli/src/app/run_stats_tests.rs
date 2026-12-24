// codechi:test zut
use super::failing_out::FailingOut;
use super::run_stats::run_stats;
use super::StatsWorld;
use crate::args::{Since, StatsArgs};

#[test]
fn control_escape_stats_json_folder_round_trip() {
    let log = "{\"time\":\"2026-11-30T12:00:00Z\",\"folder\":\"/repo\\u007f\\u009b\",\"output_tokens\":0,\"baseline_tokens\":10}\n";
    let world = StatsWorld { home: &|| None, now: &|| 0, read_log: &|_, name| (name == "savings.jsonl").then(|| log.to_owned()) };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(run_stats(&StatsArgs { since: Since::From(0), json: true }, &world, &mut out, &mut err), 0);
    assert!(err.is_empty());
    let out = String::from_utf8(out).unwrap();
    assert!(out.contains("\\u007f\\u009b"), "{out:?}");
    assert!(!out.contains('\u{7f}') && !out.contains('\u{9b}'), "{out:?}");
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(value["repositories"][0]["folder"], "/repo\u{7f}\u{9b}");
}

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
