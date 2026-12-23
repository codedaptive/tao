use super::{
    AddedLines, Changes, ChangesSince, CommitDetails, CommitSignature, NestedPin, Oid, RepoError, TrackedEntry,
};
use std::path::{Path, PathBuf};

pub trait Repo {
    fn init(&self, folder: &Path) -> Result<(), RepoError>;
    fn top(&self, dir: &Path) -> Result<PathBuf, RepoError>;
    fn resolve_revision(&self, dir: &Path, name: &str) -> Result<Option<Oid>, RepoError>;
    fn commits_between(&self, dir: &Path, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, RepoError>;
    fn commit_details(&self, dir: &Path, commit: &Oid) -> Result<CommitDetails, RepoError>;
    fn commit_signature(&self, dir: &Path, commit: &Oid) -> Result<CommitSignature, RepoError>;
    fn file_bytes_at_revision(&self, dir: &Path, revision: &Oid, path: &str) -> Result<Option<Vec<u8>>, RepoError>;
    fn read_no_follow_at_revision(&self, dir: &Path, revision: &Oid, path: &str)
        -> Result<Option<Vec<u8>>, RepoError>;
    fn changes(&self, dir: &Path, since: &ChangesSince) -> Result<Option<Changes>, RepoError>;
    fn added_lines(&self, dir: &Path, base: &Oid, paths: &[String]) -> Result<Vec<AddedLines>, RepoError>;
    fn tracked_entries(&self, dir: &Path) -> Result<Vec<TrackedEntry>, RepoError>;
    fn untracked_entries(&self, dir: &Path) -> Result<Vec<PathBuf>, RepoError>;
    fn ignored_folders(&self, dir: &Path) -> Result<Vec<String>, RepoError>;
    fn nested_repository_pins(&self, dir: &Path) -> Result<Vec<NestedPin>, RepoError>;
    fn make_working_copy_at(&self, dir: &Path, revision: &Oid, into: &Path) -> Result<(), RepoError>;
}
