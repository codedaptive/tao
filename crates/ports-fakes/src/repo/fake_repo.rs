use super::{fake_repo_commit::Commit, fake_repo_working_copy::WorkingCopy};
use ports::Oid;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Default)]
pub struct FakeRepo {
    pub(super) commits: BTreeMap<Oid, Commit>,
    pub(super) names: BTreeMap<String, Oid>,
    pub(super) copies: RefCell<BTreeMap<PathBuf, WorkingCopy>>,
}
