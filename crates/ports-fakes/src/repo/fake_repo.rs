use super::{fake_repo_commit::Commit, fake_repo_working_copy::WorkingCopy, RepoCall};
use ports::{Oid, RepoError};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Default)]
pub struct FakeRepo {
    pub(super) failures: Vec<(RepoCall, RepoError)>,
    pub(super) counts: RefCell<Vec<(RepoCall, u64)>>,
    pub(super) commits: BTreeMap<Oid, Commit>,
    pub(super) names: BTreeMap<String, Oid>,
    pub(super) copies: RefCell<BTreeMap<PathBuf, WorkingCopy>>,
    pub(super) folders: BTreeSet<PathBuf>,
    pub(super) files: BTreeSet<PathBuf>,
    pub(super) unborn: RefCell<BTreeSet<PathBuf>>,
}
