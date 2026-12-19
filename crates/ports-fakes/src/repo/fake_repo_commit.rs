use ports::{CommitDetails, CommitSignature};
use std::collections::BTreeMap;

pub(super) struct Commit {
    pub details: CommitDetails,
    pub signature: CommitSignature,
    pub files: BTreeMap<String, Vec<u8>>,
}
