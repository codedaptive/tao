// codechi:test zut

use super::embedded_sets::EMBEDDED_SETS;

#[test]
fn the_built_in_sets_are_listed_in_name_order_all_ready() {
    let ids: Vec<(&str, u32, bool)> = EMBEDDED_SETS.iter().map(|set| (set.name, set.version, set.ready)).collect();
    assert_eq!(ids, vec![("comments", 1, true), ("comments", 2, true), ("comments", 3, true), ("comments", 4, true), ("comments", 5, true), ("house", 1, true), ("house", 2, true), ("paths", 1, true), ("standard", 1, true), ("standard", 2, true), ("standard", 3, true), ("standard", 4, true), ("standard", 5, true), ("standard", 6, true)]);
}
