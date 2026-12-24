// codechi:test zut
use super::FakeRepo;
use ports::{CommitDetails, Oid, Person, Repo, RepoError};
use std::path::{Path, PathBuf};

#[test]
fn history_and_checkout() {
    let person = Person { name: "A".into(), email: "a@example.invalid".into(), date: "1700000000 +0000".into() };
    let root = Oid("root".into());
    let side = Oid("side".into());
    let child = Oid("child".into());
    let merge = Oid("merge".into());
    let top = Path::new("repo");
    let mut repo = FakeRepo::new();
    for (id, parents) in [
        (&root, vec![]),
        (&side, vec![root.clone()]),
        (&child, vec![root.clone()]),
        (&merge, vec![child.clone(), side.clone()]),
    ] {
        let details = CommitDetails {
            tree: Oid("tree".into()), parents, author: person.clone(), committer: person.clone(), message: id.0.clone(),
        };
        repo = repo.with_commit(id.clone(), details, vec![("z".into(), vec![]), ("a".into(), vec![])]);
    }
    let repo = repo.with_copy(top.into(), merge.clone(), vec![], vec!["u".into()], vec!["out/".into()], vec![]);
    let repo = repo.with_signature(&side, ports::CommitSignature {
        verdict: ports::SignatureVerdict::Good, signer: Some("A".into()), key: None,
    });
    assert_eq!(
        repo.commit_signature(top, &side),
        Ok(ports::CommitSignature {
            verdict: ports::SignatureVerdict::Good, signer: Some("A".into()), key: None,
        })
    );
    assert_eq!(
        repo.commit_signature(top, &root),
        Ok(ports::CommitSignature {
            verdict: ports::SignatureVerdict::Unsigned, signer: None, key: None,
        })
    );
    assert_eq!(repo.commits_between(top, &side, &merge), Ok(vec![child, merge]));
    let copy = top.join("copy");
    assert_eq!(repo.make_working_copy_at(top, &side, &copy), Ok(()));
    assert_eq!(repo.resolve_revision(&copy, "HEAD"), Ok(Some(side)));
    assert_eq!(repo.untracked_entries(&copy), Ok(vec![]));
    assert_eq!(repo.ignored_folders(&copy), Ok(vec![]));
    let entries = repo.tracked_entries(&copy).expect("nested checkout");
    assert_eq!(entries.iter().map(|e| &e.path).collect::<Vec<_>>(), [&PathBuf::from("a"), &PathBuf::from("z")]);
    for entry in entries {
        assert_eq!(entry.kind, ports::RevisionEntryKind::File);
        assert_eq!(entry.state, ports::WorkTreeState::CheckedOut);
    }
}

#[test]
fn repository_errors() {
    let top = Path::new("repo");
    let missing = Oid("missing".into());
    let repo = FakeRepo::new().with_folder(PathBuf::from("fresh"))
        .with_copy(top.into(), missing.clone(), vec![], vec![], vec![], vec![]);
    for (dir, error) in [
        (top, RepoError::Failed { message: "unknown commit".into(), exit_status: Some(128) }),
        (Path::new("elsewhere"), RepoError::NotAWorkingCopy),
    ] {
        assert_eq!(repo.commits_between(dir, &missing, &missing), Err(error.clone()));
        assert_eq!(repo.commit_details(dir, &missing), Err(error.clone()));
        assert_eq!(repo.commit_signature(dir, &missing), Err(error.clone()));
        assert_eq!(repo.file_bytes_at_revision(dir, &missing, "a"), Err(error.clone()));
        assert_eq!(repo.read_no_follow_at_revision(dir, &missing, "a"), Err(error.clone()));
        assert_eq!(repo.changes(dir, &ports::ChangesSince::Revision(missing.clone())), Err(error.clone()));
        assert_eq!(repo.added_lines(dir, &missing, &[]), Err(error.clone()));
        assert_eq!(repo.make_working_copy_at(dir, &missing, Path::new("copy")), Err(error));
    }
    for id in [Oid("abc".into()), Oid("a".repeat(65))] {
        let error = RepoError::Failed { message: "unknown commit".into(), exit_status: Some(128) };
        assert_eq!(repo.read_no_follow_at_revision(top, &id, "a"), Err(error.clone()), "read {id:?}");
        assert_eq!(repo.file_bytes_at_revision(top, &id, "a"), Err(error), "bytes {id:?}");
    }
    let outside = Path::new("repo2");
    assert_eq!(repo.resolve_revision(outside, "HEAD"), Err(RepoError::NotAWorkingCopy));
    assert_eq!(repo.tracked_entries(outside), Err(RepoError::NotAWorkingCopy));
    assert_eq!(repo.untracked_entries(outside), Err(RepoError::NotAWorkingCopy));
    assert_eq!(repo.ignored_folders(outside), Err(RepoError::NotAWorkingCopy));
    assert_eq!(repo.nested_repository_pins(outside), Err(RepoError::NotAWorkingCopy));
    let fresh = Path::new("fresh");
    assert_eq!(repo.init(fresh), Ok(()));
    assert_eq!(repo.init(fresh), Ok(()), "reinit fresh folder");
    let error = RepoError::Failed { message: "unborn repository".into(), exit_status: Some(128) };
    assert_eq!(repo.resolve_revision(fresh, "HEAD"), Err(error.clone()));
    assert_eq!(repo.tracked_entries(fresh), Err(error.clone()));
    assert_eq!(repo.untracked_entries(fresh), Err(error.clone()));
    assert_eq!(repo.ignored_folders(fresh), Err(error.clone()));
    assert_eq!(repo.nested_repository_pins(fresh), Err(error));
}
