use super::Oid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangesSince {
    Revision(Oid),
    LastRevision,
}
