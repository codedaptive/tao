// codechi:test zut

use super::stats_totals_of::stats_totals_of;
use crate::output::{RepositoryTotal, StatsTotals};

const EDGE: u64 = 1_795_680_000;

fn line(time: &str, folder: &str, output: u64, baseline: u64) -> String {
    format!(
        r#"{{"time":"{time}","folder":"{folder}","verb":"check","output_tokens":{output},"baseline_tokens":{baseline},"session":null}}"#
    )
}

fn repository(folder: &str, checks: u64, tokens_saved: u64) -> RepositoryTotal {
    RepositoryTotal { folder: folder.to_string(), checks, tokens_saved }
}

fn totals(repositories: Vec<RepositoryTotal>, checks: u64, tokens_saved: u64) -> StatsTotals {
    StatsTotals { since: EDGE, repositories, checks, tokens_saved }
}

#[test]
fn stats_totals_of_sums_the_period_per_folder() {
    let at_edge = line("2026-11-26T08:00:00Z", "/b", 10, 110);
    let second_before = line("2026-11-26T07:59:59Z", "/b", 0, 5000);
    let later_b = line("2026-11-27T00:00:00Z", "/b", 50, 1050);
    let a = line("2026-11-26T09:00:00Z", "/a", 47, 1000);
    let over = line("2026-11-26T09:00:00Z", "/c", 300, 200);
    let tie = line("2026-11-26T10:00:00Z", "/a", 10, 110);
    let text_b = format!("{at_edge}\n{second_before}\n\n   \n{later_b}\n");
    let rows: Vec<(&str, Vec<String>, (StatsTotals, usize))> = vec![
        (
            "folder and overall totals saturate",
            vec![line("2026-11-26T08:00:00Z", "/b", 0, u64::MAX), at_edge.clone(), tie.clone()],
            (totals(vec![repository("/b", 2, u64::MAX), repository("/a", 1, 100)], 3, u64::MAX), 0),
        ),
        ("nothing", vec![], (totals(vec![], 0, 0), 0)),
        ("the edge counts, a second before does not", vec![format!("{at_edge}\n{second_before}\n")], (totals(vec![repository("/b", 1, 100)], 1, 100), 0)),
        ("blank lines ignored, one folder summed", vec![text_b.clone()], (totals(vec![repository("/b", 2, 1100)], 2, 1100), 0)),
        ("output above baseline saves 0", vec![over.clone()], (totals(vec![repository("/c", 1, 0)], 1, 0), 0)),
        (
            "both texts summed, most saved first",
            vec![a.clone(), text_b],
            (totals(vec![repository("/b", 2, 1100), repository("/a", 1, 953)], 3, 2053), 0),
        ),
        (
            "a tie goes by folder",
            vec![format!("{over}\n{at_edge}\n{tie}\n")],
            (totals(vec![repository("/a", 1, 100), repository("/b", 1, 100), repository("/c", 1, 0)], 3, 200), 0),
        ),
        (
            "bad lines skipped and counted, in the period or not",
            vec![
                "not json\n[1,2]\n".to_string(),
                format!("{a}\n{{\"time\":\"2026-11-26T09:00:00Z\",\"folder\":\"/a\",\"output_tokens\":1}}\n"),
                r#"{"time":"2026-11-26","folder":"/a","output_tokens":1,"baseline_tokens":2}"#.to_string(),
                r#"{"time":"2026-11-26T09:00:00Z","folder":7,"output_tokens":1,"baseline_tokens":2}"#.to_string(),
                r#"{"time":"2026-11-26T09:00:00Z","folder":"/a","output_tokens":-1,"baseline_tokens":2}"#.to_string(),
                r#"{"time":"1999-01-01T00:00:00Z","folder":"/a","output_tokens":1,"baseline_tokens":"2"}"#.to_string(),
            ],
            (totals(vec![repository("/a", 1, 953)], 1, 953), 7),
        ),
    ];
    for (case, logs, expected) in rows {
        let logs: Vec<&str> = logs.iter().map(String::as_str).collect();
        assert_eq!(stats_totals_of(&logs, EDGE), expected, "{case}");
    }
}
