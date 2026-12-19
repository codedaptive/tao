// codechi:test zut
use super::work_tree_state::work_tree_state;
use ccvcslib::WorkTreeState as Git;
use ports::WorkTreeState;

#[test]
fn maps_work_tree_state() {
    for (input, expected) in [
        (Git::CheckedOut, WorkTreeState::CheckedOut),
        (Git::LeftOut, WorkTreeState::LeftOut),
        (Git::Missing, WorkTreeState::Missing),
    ] {
        assert_eq!(work_tree_state(input), expected);
    }
}
