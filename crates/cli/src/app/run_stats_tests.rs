// codechi:test zit
//! ZUT for run_stats.rs through a fake StatsWorld: both log files read and summed, each kind of period's start, text
//! and `--json`, no log or no home folder (zero totals, exit 0), and the count of skipped lines on stderr once.

use super::run_stats::run_stats;
use super::StatsWorld;
use crate::args::{Since, StatsArgs};
use std::path::{Path, PathBuf};

const METHOD: &str = "These figures are estimates: characters / 4 of the engines' raw output less cctao's answer, an \
                      upper bound against reading that output whole.\n";

/// Each line: time, folder, output tokens, baseline tokens. Now is 2026-12-01T00:00:00Z.
const OLDER: &str = "{\"time\":\"2026-11-24T00:00:00Z\",\"folder\":\"/a\",\"output_tokens\":0,\"baseline_tokens\":400}\n";
const CURRENT: &str = "{\"time\":\"2026-11-30T12:00:00Z\",\"folder\":\"/a\",\"output_tokens\":100,\"baseline_tokens\":1100}\n\
                       {\"time\":\"2026-11-30T23:00:00Z\",\"folder\":\"/b\",\"output_tokens\":0,\"baseline_tokens\":50}\n\
                       {\"time\":\"2026-11-23T23:59:59Z\",\"folder\":\"/b\",\"output_tokens\":0,\"baseline_tokens\":9999}\n";

fn stats(since: Since, json: bool, home: Option<&str>, files: &[(&str, String)]) -> (u8, String, String) {
    let home_path = || home.map(PathBuf::from);
    let read_log = |at: Option<&Path>, name: &str| {
        let text = files.iter().find(|(file, _)| *file == name).map(|(_, text)| text.clone());
        text.filter(|_| at == Some(Path::new("/h")))
    };
    let world = StatsWorld { home: &home_path, now: &|| 1_796_083_200, read_log: &read_log };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_stats(&StatsArgs { since, json }, &world, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn conditions_stats_epoch() {
    for (case, since) in [
        ("days before epoch", Since::Days(21_000)), ("days overflow", Since::Days(u64::MAX / 86_400 + 1)),
        ("hours before epoch", Since::Hours(500_000)), ("hours overflow", Since::Hours(u64::MAX / 3600 + 1)),
    ] {
        let (code, out, err) = stats(since, true, Some("/h"), &[]);
        assert_eq!((code, err.as_str()), (0, ""), "{case}");
        let json: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(json["since"], "1970-01-01T00:00:00Z", "{case}");
    }
}

#[test]
fn run_stats_prints_the_totals_of_both_logs() {
    let both = [("savings.jsonl.1", OLDER.to_string()), ("savings.jsonl", CURRENT.to_string())];
    let bad = [("savings.jsonl.1", format!("oops\n{OLDER}")), ("savings.jsonl", format!("{{}}\n{CURRENT}"))];
    let zero = format!("total  0 checks  ≈ 0 tokens saved\n{METHOD}");
    let rows: Vec<(&str, Since, bool, Option<&str>, &[(&str, String)], String, &str)> = vec![
        (
            "7 days: both files, the edge counts",
            Since::Days(7),
            false,
            Some("/h"),
            &both,
            format!("/a  2 checks  ≈ 1,400 tokens saved\n/b  1 checks  ≈ 50 tokens saved\ntotal  3 checks  ≈ 1,450 tokens saved\n{METHOD}"),
            "",
        ),
        (
            "30 days: everything, most saved first",
            Since::Days(30),
            false,
            Some("/h"),
            &both,
            format!("/b  2 checks  ≈ 10,049 tokens saved\n/a  2 checks  ≈ 1,400 tokens saved\ntotal  4 checks  ≈ 11,449 tokens saved\n{METHOD}"),
            "",
        ),
        (
            "1 hour: the edge counts",
            Since::Hours(1),
            false,
            Some("/h"),
            &both,
            format!("/b  1 checks  ≈ 50 tokens saved\ntotal  1 checks  ≈ 50 tokens saved\n{METHOD}"),
            "",
        ),
        (
            "from 2026-11-30",
            Since::From(1_795_996_800),
            false,
            Some("/h"),
            &both,
            format!("/a  1 checks  ≈ 1,000 tokens saved\n/b  1 checks  ≈ 50 tokens saved\ntotal  2 checks  ≈ 1,050 tokens saved\n{METHOD}"),
            "",
        ),
        (
            "json",
            Since::Days(7),
            true,
            Some("/h"),
            &both,
            format!(
                "{{\"since\":\"2026-11-24T00:00:00Z\",\"repositories\":[{{\"folder\":\"/a\",\"checks\":2,\"tokens_saved\":1400}},\
                 {{\"folder\":\"/b\",\"checks\":1,\"tokens_saved\":50}}],\"total\":{{\"checks\":3,\"tokens_saved\":1450}},\
                 \"estimate\":true,\"method\":\"{}\"}}\n",
                METHOD.trim_end()
            ),
            "",
        ),
        ("no log", Since::Days(7), false, Some("/h"), &[], zero.clone(), ""),
        ("no home folder", Since::Days(7), false, None, &both, zero, ""),
        (
            "bad lines in both files: one count",
            Since::Days(7),
            false,
            Some("/h"),
            &bad,
            format!("/a  2 checks  ≈ 1,400 tokens saved\n/b  1 checks  ≈ 50 tokens saved\ntotal  3 checks  ≈ 1,450 tokens saved\n{METHOD}"),
            "cctao: skipped 2 savings log line(s) that did not parse\n",
        ),
    ];
    for (case, since, json, home, files, expected_out, expected_err) in rows {
        assert_eq!(stats(since, json, home, files), (0, expected_out, expected_err.to_string()), "{case}");
    }
}
