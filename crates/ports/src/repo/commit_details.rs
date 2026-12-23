use super::{Oid, Person};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitDetails {
    pub tree: Oid,
    pub parents: Vec<Oid>,
    pub author: Person,
    pub committer: Person,
    pub message: String,
}
