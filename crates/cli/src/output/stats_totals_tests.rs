// codechi:test zit
//! Tests for stats_totals.rs: the derives it carries (Clone, PartialEq, Debug) tell each field apart.

use super::{RepositoryTotal, StatsTotals};

fn totals(since: u64, folders: &[&str], checks: u64, tokens_saved: u64) -> StatsTotals {
    let repositories = folders
        .iter()
        .map(|f| RepositoryTotal { folder: f.to_string(), checks: 1, tokens_saved: 10 })
        .collect();
    StatsTotals { since, repositories, checks, tokens_saved }
}

#[test]
fn stats_totals_clones_compares_by_each_field_and_debugs() {
    let value = totals(100, &["/r/a"], 1, 10);
    assert_eq!(value.clone(), totals(100, &["/r/a"], 1, 10));
    let differing = [
        ("since", totals(101, &["/r/a"], 1, 10)),
        ("repositories", totals(100, &["/r/b"], 1, 10)),
        ("checks", totals(100, &["/r/a"], 2, 10)),
        ("tokens_saved", totals(100, &["/r/a"], 1, 11)),
    ];
    for (row, other) in differing {
        assert_ne!(value, other, "row {row}");
    }
    assert_eq!(
        format!("{value:?}"),
        r#"StatsTotals { since: 100, repositories: [RepositoryTotal { folder: "/r/a", checks: 1, tokens_saved: 10 }], checks: 1, tokens_saved: 10 }"#
    );
}
