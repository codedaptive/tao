// codechi:test zit
//! Unit tests for stats_text.rs: the exact text for two repositories and for no repository.

use super::stats_text::stats_text;
use super::{RepositoryTotal, StatsTotals};

fn repository(folder: &str, checks: u64, tokens_saved: u64) -> RepositoryTotal {
    RepositoryTotal { folder: folder.to_string(), checks, tokens_saved }
}

#[test]
fn stats_text_prints_each_repository_the_total_and_the_method() {
    let two = StatsTotals {
        since: 1_795_680_000,
        repositories: vec![repository("/work/tao", 1_204, 2_161_007), repository("/work/moot", 3, 953)],
        checks: 1_207,
        tokens_saved: 2_161_960,
    };
    let empty = StatsTotals { since: 0, repositories: vec![], checks: 0, tokens_saved: 0 };
    let rows: [(&str, StatsTotals, &str); 2] = [
        (
            "two repositories",
            two,
            "/work/tao  1,204 checks  ≈ 2,161,007 tokens saved\n\
             /work/moot  3 checks  ≈ 953 tokens saved\n\
             total  1,207 checks  ≈ 2,161,960 tokens saved\n\
             These figures are estimates: characters / 4 of the engines' raw output less cctao's answer, an upper bound \
             against reading that output whole.\n",
        ),
        (
            "nothing in the period",
            empty,
            "total  0 checks  ≈ 0 tokens saved\n\
             These figures are estimates: characters / 4 of the engines' raw output less cctao's answer, an upper bound \
             against reading that output whole.\n",
        ),
    ];
    for (case, totals, expected) in rows {
        assert_eq!(stats_text(&totals), expected, "{case}");
    }
}
