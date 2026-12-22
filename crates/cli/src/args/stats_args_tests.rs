// codechi:test zit
//! Tests for stats_args.rs: the derives Command relies on (Clone, PartialEq, Debug) tell since and json apart.

use super::{Since, StatsArgs};

#[test]
fn stats_args_clones_compares_by_each_field_and_debugs() {
    let value = StatsArgs { since: Since::Days(7), json: false };
    assert_eq!(value.clone(), StatsArgs { since: Since::Days(7), json: false });
    let differing = [
        ("since", StatsArgs { since: Since::Hours(7), json: false }),
        ("json", StatsArgs { since: Since::Days(7), json: true }),
    ];
    for (row, other) in differing {
        assert_ne!(value, other, "row {row}");
    }
    assert_eq!(format!("{value:?}"), "StatsArgs { since: Days(7), json: false }");
}
