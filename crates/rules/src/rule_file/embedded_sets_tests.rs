// codechi:test zut
//! ZUT for embedded_sets.rs.

use super::embedded_sets::EMBEDDED_SETS;

#[test]
fn the_built_in_sets_are_listed_in_name_order_all_ready() {
    let ids: Vec<(&str, u32, bool)> = EMBEDDED_SETS.iter().map(|set| (set.name, set.version, set.ready)).collect();
    assert_eq!(ids, vec![("comments", 1, true), ("comments", 2, true), ("house", 1, true), ("house", 2, true), ("standard", 1, true), ("standard", 2, true), ("standard", 3, true)]);
}

#[test]
fn each_set_text_says_version_1() {
    for set in EMBEDDED_SETS {
        assert!(set.text.lines().any(|line| line == "version = 1"), "{}@{}: {:?}", set.name, set.version, set.text);
    }
}
