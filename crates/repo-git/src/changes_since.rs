use super::revision::revision;
use ccvcslib::ChangesSince;

pub(super) fn changes_since(since: &ports::ChangesSince) -> ChangesSince {
    match since {
        ports::ChangesSince::Revision(id) => ChangesSince::Revision(revision(id)),
        ports::ChangesSince::LastRevision => ChangesSince::LastRevision,
    }
}
