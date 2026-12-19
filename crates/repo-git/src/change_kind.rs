use ccvcslib::ChangeKind as Git;
use ports::ChangeKind;

pub(super) fn change_kind(value: Git) -> ChangeKind {
    match value {
        Git::Added => ChangeKind::Added,
        Git::Changed => ChangeKind::Changed,
        Git::Deleted => ChangeKind::Deleted,
        Git::Renamed { from } => ChangeKind::Renamed { from },
    }
}
