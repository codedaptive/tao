use super::oid::oid;
use super::person::person;
use ports::CommitDetails;

pub(super) fn commit_details(value: ccvcslib::CommitDetails) -> CommitDetails {
    CommitDetails {
        tree: oid(value.tree),
        parents: value.parents.into_iter().map(oid).collect(),
        author: person(value.author),
        committer: person(value.committer),
        message: value.message,
    }
}
