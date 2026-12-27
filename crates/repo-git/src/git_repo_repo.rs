use crate::{
    added_lines::added_lines, changes::changes, changes_since::changes_since, commit_details::commit_details,
    commit_signature::commit_signature, nested_pin::nested_pin, oid::oid,
    read_no_follow_at_revision::read_no_follow_at_revision, repo_error::repo_error,
    revision::revision, tracked_entry::tracked_entry, GitRepo,
};
use ccvcslib::Vcs;
use ports::{AddedLines, Changes, ChangesSince, CommitDetails, CommitSignature, NestedPin, Oid, Repo, RepoError, TrackedEntry};
use std::path::{Path, PathBuf};

impl Repo for GitRepo {
    fn init(&self, folder: &Path) -> Result<(), RepoError> {
        let result = self.0.make_repository(folder);
        self.1.forget_tops();
        result.map_err(repo_error)
    }

    fn top(&self, dir: &Path) -> Result<PathBuf, RepoError> {
        self.0.working_copy_root(dir).map_err(repo_error)
    }

    fn resolve_revision(&self, dir: &Path, name: &str) -> Result<Option<Oid>, RepoError> {
        self.0.resolve_revision(dir, name).map(|answer| answer.map(oid)).map_err(repo_error)
    }

    fn commits_between(&self, dir: &Path, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, RepoError> {
        self.0.commits_between(dir, &revision(base), &revision(tip))
            .map(|ids| ids.into_iter().map(oid).collect())
            .map_err(repo_error)
    }

    fn commit_details(&self, dir: &Path, commit: &Oid) -> Result<CommitDetails, RepoError> {
        self.0.commit_details(dir, &revision(commit)).map(commit_details).map_err(repo_error)
    }

    fn commit_signature(&self, dir: &Path, commit: &Oid) -> Result<CommitSignature, RepoError> {
        self.0.commit_signature(dir, &revision(commit)).map(commit_signature).map_err(repo_error)
    }

    fn file_bytes_at_revision(&self, dir: &Path, id: &Oid, path: &str) -> Result<Option<Vec<u8>>, RepoError> {
        self.0.file_bytes_at_revision(dir, &revision(id), path).map_err(repo_error)
    }

    fn read_no_follow_at_revision(&self, dir: &Path, id: &Oid, path: &str) -> Result<Option<Vec<u8>>, RepoError> {
        self.1.probe_once(
            dir,
            &id.0,
            || self.0.working_copy_root(dir),
            || self.0.file_bytes_at_revision(dir, &revision(id), ".").map(|_| ()),
        ).map_err(repo_error)?;
        let tree = if ccvcslib_text::is_full_revision_id(&id.0) {
            revision(id)
        } else {
            match self.0.resolve_revision(dir, &id.0).map_err(repo_error)? {
                Some(tree) => tree,
                None => return Ok(None),
            }
        };
        read_no_follow_at_revision(
            self.0.tree_entry(dir, &tree, Path::new(path)),
            |blob| self.0.stored_contents(dir, &[blob.0]),
            || self.0.file_bytes_at_revision(dir, &revision(id), path),
        )
    }

    fn changes(&self, dir: &Path, since: &ChangesSince) -> Result<Option<Changes>, RepoError> {
        self.0.changes(dir, &changes_since(since)).map(|answer| answer.map(changes)).map_err(repo_error)
    }

    fn added_lines(&self, dir: &Path, base: &Oid, paths: &[String]) -> Result<Vec<AddedLines>, RepoError> {
        self.0.added_lines(dir, &revision(base), paths)
            .map(|files| files.into_iter().map(added_lines).collect())
            .map_err(repo_error)
    }

    fn tracked_entries(&self, dir: &Path) -> Result<Vec<TrackedEntry>, RepoError> {
        self.0.tracked_entries(dir).map_err(repo_error)?.into_iter().map(tracked_entry).collect()
    }

    fn untracked_entries(&self, dir: &Path) -> Result<Vec<PathBuf>, RepoError> {
        self.0.untracked_entries(dir).map_err(repo_error)
    }

    fn ignored_folders(&self, dir: &Path) -> Result<Vec<String>, RepoError> {
        self.0.ignored_folders(dir).map_err(repo_error)
    }

    fn nested_repository_pins(&self, dir: &Path) -> Result<Vec<NestedPin>, RepoError> {
        self.0.nested_repository_pins(dir)
            .map(|pins| pins.into_iter().map(nested_pin).collect())
            .map_err(repo_error)
    }

    fn make_working_copy_at(&self, dir: &Path, id: &Oid, into: &Path) -> Result<(), RepoError> {
        self.0.make_working_copy_at(dir, &revision(id), into).map_err(repo_error)
    }
}
