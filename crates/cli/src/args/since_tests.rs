// codechi:test zut
//! Tests for since.rs: the derives Command relies on (Clone, PartialEq, Debug) tell each variant and count apart.

use super::Since;

#[test]
fn since_clones_compares_by_variant_and_count_and_debugs() {
    assert_eq!(Since::Days(7).clone(), Since::Days(7));
    let differing = [
        ("Hours", Since::Hours(7)),
        ("From", Since::From(7)),
        ("count", Since::Days(8)),
    ];
    for (row, other) in differing {
        assert_ne!(Since::Days(7), other, "row {row}");
    }
    let debug = [
        (Since::Days(7), "Days(7)"),
        (Since::Hours(24), "Hours(24)"),
        (Since::From(1_765_411_200), "From(1765411200)"),
    ];
    for (value, text) in debug {
        assert_eq!(format!("{value:?}"), text);
    }
}
