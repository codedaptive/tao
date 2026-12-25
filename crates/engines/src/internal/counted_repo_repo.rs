use crate::counted_repo::CountedRepo;
use ports::{AddedLines, Changes, ChangesSince, CommitDetails, CommitSignature, NestedPin, Oid, Repo, RepoError, TrackedEntry};
use std::path::{Path, PathBuf};

impl Repo for CountedRepo {
    fn init(&self, folder: &Path) -> Result<(), RepoError> {
        self.inner.init(folder)
    }

    fn top(&self, dir: &Path) -> Result<PathBuf, RepoError> {
        self.inner.top(dir)
    }

    fn resolve_revision(&self, dir: &Path, name: &str) -> Result<Option<Oid>, RepoError> {
        self.inner.resolve_revision(dir, name)
    }

    fn commits_between(&self, dir: &Path, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, RepoError> {
        self.inner.commits_between(dir, base, tip)
    }

    fn commit_details(&self, dir: &Path, commit: &Oid) -> Result<CommitDetails, RepoError> {
        self.inner.commit_details(dir, commit)
    }

    fn commit_signature(&self, dir: &Path, commit: &Oid) -> Result<CommitSignature, RepoError> {
        self.inner.commit_signature(dir, commit)
    }

    fn file_bytes_at_revision(&self, dir: &Path, revision: &Oid, path: &str) -> Result<Option<Vec<u8>>, RepoError> {
        self.inner.file_bytes_at_revision(dir, revision, path)
    }

    fn read_no_follow_at_revision(&self, dir: &Path, revision: &Oid, path: &str) -> Result<Option<Vec<u8>>, RepoError> {
        self.inner.read_no_follow_at_revision(dir, revision, path)
    }

    fn changes(&self, dir: &Path, since: &ChangesSince) -> Result<Option<Changes>, RepoError> {
        self.inner.changes(dir, since)
    }

    fn added_lines(&self, dir: &Path, base: &Oid, paths: &[String]) -> Result<Vec<AddedLines>, RepoError> {
        self.inner.added_lines(dir, base, paths)
    }

    fn tracked_entries(&self, dir: &Path) -> Result<Vec<TrackedEntry>, RepoError> {
        self.listings.set(self.listings.get() + 1);
        self.inner.tracked_entries(dir)
    }

    fn untracked_entries(&self, dir: &Path) -> Result<Vec<PathBuf>, RepoError> {
        self.untracked.set(self.untracked.get() + 1);
        self.inner.untracked_entries(dir)
    }

    fn ignored_folders(&self, dir: &Path) -> Result<Vec<String>, RepoError> {
        self.inner.ignored_folders(dir)
    }

    fn nested_repository_pins(&self, dir: &Path) -> Result<Vec<NestedPin>, RepoError> {
        self.inner.nested_repository_pins(dir)
    }

    fn make_working_copy_at(&self, dir: &Path, revision: &Oid, into: &Path) -> Result<(), RepoError> {
        self.inner.make_working_copy_at(dir, revision, into)
    }
}
