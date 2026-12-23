use super::{fake_repo_working_copy::WorkingCopy, FakeRepo, RepoCall};
use ports::{
    AddedLines, Changes, ChangesSince, CommitDetails, CommitSignature, NestedPin, Oid, Repo, RepoError,
    RevisionEntryKind, TrackedEntry, WorkTreeState,
};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

impl Repo for FakeRepo {
    fn init(&self, folder: &Path) -> Result<(), RepoError> {
        self.injected(RepoCall::Init)?;
        let mut unborn = self.unborn.borrow_mut();
        if self.copies.borrow().contains_key(folder) || unborn.contains(folder) {
            return Ok(());
        }
        if !self.folders.contains(folder) || self.files.contains(folder) {
            return Err(RepoError::NotAWorkingCopy);
        }
        unborn.insert(folder.to_owned());
        Ok(())
    }

    fn top(&self, dir: &Path) -> Result<PathBuf, RepoError> {
        self.injected(RepoCall::Top)?;
        self.top_of(dir)
    }

    fn resolve_revision(&self, dir: &Path, name: &str) -> Result<Option<Oid>, RepoError> {
        self.injected(RepoCall::ResolveRevision)?;
        let copy = self.copy(dir)?;
        Ok(match name {
            "HEAD" => Some(copy.head.clone()),
            _ => self.names.get(name).cloned(),
        })
    }

    fn commits_between(&self, dir: &Path, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, RepoError> {
        self.injected(RepoCall::CommitsBetween)?;
        self.copy(dir)?;
        let mut seen = BTreeSet::new();
        self.history(base, &mut seen)?;
        self.history(tip, &mut seen)
    }

    fn commit_details(&self, dir: &Path, commit: &Oid) -> Result<CommitDetails, RepoError> {
        self.injected(RepoCall::CommitDetails)?;
        self.copy(dir)?;
        Ok(self.commit(commit)?.details.clone())
    }

    fn commit_signature(&self, dir: &Path, commit: &Oid) -> Result<CommitSignature, RepoError> {
        self.injected(RepoCall::CommitSignature)?;
        self.copy(dir)?;
        Ok(self.commit(commit)?.signature.clone())
    }

    fn file_bytes_at_revision(&self, dir: &Path, revision: &Oid, path: &str) -> Result<Option<Vec<u8>>, RepoError> {
        self.injected(RepoCall::FileBytesAtRevision)?;
        self.copy(dir)?;
        Ok(self.commit(revision)?.files.get(path).map(|(_, bytes)| bytes.clone()))
    }

    fn read_no_follow_at_revision(
        &self, dir: &Path, revision: &Oid, path: &str,
    ) -> Result<Option<Vec<u8>>, RepoError> {
        self.injected(RepoCall::ReadNoFollowAtRevision)?;
        self.copy(dir)?;
        let commit = self.commit(revision)?;
        Ok(match commit.files.get(path) {
            Some((RevisionEntryKind::File | RevisionEntryKind::ExecutableFile, bytes)) => Some(bytes.clone()),
            _ => None,
        })
    }

    fn changes(&self, dir: &Path, since: &ChangesSince) -> Result<Option<Changes>, RepoError> {
        self.injected(RepoCall::Changes)?;
        let copy = self.copy(dir)?;
        if let ChangesSince::Revision(id) = since {
            self.commit(id)?;
        }
        Ok(copy.changes.iter().rev().find(|(key, _)| key == since).map(|(_, value)| value.clone()))
    }

    fn added_lines(&self, dir: &Path, base: &Oid, paths: &[String]) -> Result<Vec<AddedLines>, RepoError> {
        self.injected(RepoCall::AddedLines)?;
        let copy = self.copy(dir)?;
        self.commit(base)?;
        let mut lines = copy.lines.get(base).cloned().unwrap_or_default();
        if !paths.is_empty() {
            lines.retain(|entry| paths.iter().any(|p| entry.path == Path::new(p)));
        }
        Ok(lines)
    }

    fn tracked_entries(&self, dir: &Path) -> Result<Vec<TrackedEntry>, RepoError> {
        self.injected(RepoCall::TrackedEntries)?;
        Ok(self.copy(dir)?.tracked.clone())
    }

    fn untracked_entries(&self, dir: &Path) -> Result<Vec<PathBuf>, RepoError> {
        self.injected(RepoCall::UntrackedEntries)?;
        Ok(self.copy(dir)?.untracked.clone())
    }

    fn ignored_folders(&self, dir: &Path) -> Result<Vec<String>, RepoError> {
        self.injected(RepoCall::IgnoredFolders)?;
        Ok(self.copy(dir)?.ignored.clone())
    }

    fn nested_repository_pins(&self, dir: &Path) -> Result<Vec<NestedPin>, RepoError> {
        self.injected(RepoCall::NestedRepositoryPins)?;
        Ok(self.copy(dir)?.pins.clone())
    }

    fn make_working_copy_at(&self, dir: &Path, revision: &Oid, into: &Path) -> Result<(), RepoError> {
        self.injected(RepoCall::MakeWorkingCopyAt)?;
        self.copy(dir)?;
        let commit = self.commit(revision)?;
        let mut copies = self.copies.borrow_mut();
        if copies.contains_key(into) {
            return Err(RepoError::Failed { message: "working copy exists".into(), exit_status: Some(128) });
        }
        let mut tracked: Vec<_> = commit.files.iter().map(|(path, (kind, _))| TrackedEntry {
            path: PathBuf::from(path),
            kind: *kind,
            state: WorkTreeState::CheckedOut,
        }).collect();
        tracked.sort_by(|a, b| a.path.cmp(&b.path));
        copies.insert(into.to_owned(), WorkingCopy {
            head: revision.clone(), tracked, untracked: vec![], ignored: vec![], pins: vec![],
            changes: vec![], lines: Default::default(),
        });
        Ok(())
    }
}
