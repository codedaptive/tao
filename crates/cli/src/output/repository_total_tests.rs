// codechi:test zut
//! Tests for repository_total.rs: the derives it carries (Clone, PartialEq, Debug) tell each field apart.

use super::RepositoryTotal;

fn total(folder: &str, checks: u64, tokens_saved: u64) -> RepositoryTotal {
    RepositoryTotal { folder: folder.to_string(), checks, tokens_saved }
}

#[test]
fn repository_total_clones_compares_by_each_field_and_debugs() {
    let value = total("/r/a", 3, 120);
    assert_eq!(value.clone(), total("/r/a", 3, 120));
    let differing = [
        ("folder", total("/r/b", 3, 120)),
        ("checks", total("/r/a", 4, 120)),
        ("tokens_saved", total("/r/a", 3, 121)),
    ];
    for (row, other) in differing {
        assert_ne!(value, other, "row {row}");
    }
    assert_eq!(
        format!("{value:?}"),
        r#"RepositoryTotal { folder: "/r/a", checks: 3, tokens_saved: 120 }"#
    );
}
