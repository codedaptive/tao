// codechi:test zut
//! Unit tests for record_by_hand_next.rs: exact guidance naming the record and the recorded folders still there.

use std::path::Path;

use super::record_by_hand_next::record_by_hand_next;

#[test]
fn record_and_remaining_folders_are_named_in_the_given_order() {
    let record = Path::new("/h/.local/state/cctao/installed");
    let rows: [(&[&Path], &str); 3] = [
        (&[], "Fix the cause above, then remove /h/.local/state/cctao/installed by hand."),
        (
            &[Path::new("/h/.local")],
            "Fix the cause above, then remove /h/.local/state/cctao/installed by hand, \
             and each of these folders only if it is empty: /h/.local.",
        ),
        (
            &[Path::new("/h/.local/state/cctao"), Path::new("/h/.local")],
            "Fix the cause above, then remove /h/.local/state/cctao/installed by hand, \
             and each of these folders only if it is empty: /h/.local/state/cctao, /h/.local.",
        ),
    ];
    for (left, expected) in rows {
        assert_eq!(record_by_hand_next(record, left), expected, "left: {left:?}");
    }
}
