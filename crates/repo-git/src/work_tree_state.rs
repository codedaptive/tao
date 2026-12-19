use ccvcslib::WorkTreeState as Git;
use ports::WorkTreeState;

pub(super) fn work_tree_state(value: Git) -> WorkTreeState {
    match value {
        Git::CheckedOut => WorkTreeState::CheckedOut,
        Git::LeftOut => WorkTreeState::LeftOut,
        Git::Missing => WorkTreeState::Missing,
    }
}
