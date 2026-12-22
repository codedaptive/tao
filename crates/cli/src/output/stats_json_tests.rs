// codechi:test zit
//! Unit tests for stats_json.rs: the exact JSON for two repositories (one folder needing escapes) and for no repository.

use super::stats_json::stats_json;
use super::{RepositoryTotal, StatsTotals};

fn repository(folder: &str, checks: u64, tokens_saved: u64) -> RepositoryTotal {
    RepositoryTotal { folder: folder.to_string(), checks, tokens_saved }
}

#[test]
fn stats_json_prints_one_object_in_key_order() {
    let two = StatsTotals {
        since: 1_795_680_000,
        repositories: vec![repository("/work/tao", 1_204, 2_161_007), repository("C:\\work\\\"q\"", 3, 953)],
        checks: 1_207,
        tokens_saved: 2_161_960,
    };
    let empty = StatsTotals { since: 0, repositories: vec![], checks: 0, tokens_saved: 0 };
    let rows: [(&str, StatsTotals, &str); 2] = [
        (
            "two repositories",
            two,
            r#"{"since":"2026-11-26T08:00:00Z","repositories":[{"folder":"/work/tao","checks":1204,"tokens_saved":2161007},{"folder":"C:\\work\\\"q\"","checks":3,"tokens_saved":953}],"total":{"checks":1207,"tokens_saved":2161960},"estimate":true,"method":"These figures are estimates: characters / 4 of the engines' raw output less cctao's answer, an upper bound against reading that output whole."}"#,
        ),
        (
            "nothing in the period",
            empty,
            r#"{"since":"1970-01-01T00:00:00Z","repositories":[],"total":{"checks":0,"tokens_saved":0},"estimate":true,"method":"These figures are estimates: characters / 4 of the engines' raw output less cctao's answer, an upper bound against reading that output whole."}"#,
        ),
    ];
    for (case, totals, expected) in rows {
        assert_eq!(stats_json(&totals), expected, "{case}");
    }
}
