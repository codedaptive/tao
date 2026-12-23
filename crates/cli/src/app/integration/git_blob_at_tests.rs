// codechi:test zit
use super::real_ports::real_ports;
use super::real_report_ports::real_report_ports;
use super::home::Home;
use crate::app::{git_blob_at::git_blob_at, git_commit_details::git_commit_details,
    git_commit_signature::git_commit_signature, git_commits_between::git_commits_between, BaselineWorld};
use report::Oid;
use std::fs;

#[test]
fn history_reads() {
    let world = BaselineWorld::real(real_ports(), real_report_ports());
    let git = &repo_git::GitRepo::default();
    let repo = Home((world.make_folder)().unwrap());
    let commit = |data: &[u8]| {
        fs::write(repo.0.join("data"), data).unwrap();
        Oid::parse(&(world.commit_all)(&repo.0).unwrap()).unwrap()
    };
    let base = commit(&[255]);
    let middle = commit(&[2]);
    let head = commit(&[3]);
    assert_eq!(git_blob_at(git, &repo.0, &base, "data").unwrap(), Some(vec![255]), "binary");
    assert_eq!(git_blob_at(git, &repo.0, &base, "missing").unwrap(), None, "absent");
    assert_eq!(git_commits_between(git, &repo.0, &base, &head).unwrap(), [middle, head.clone()], "order");
    assert!(git_commits_between(git, &repo.0, &head, &head).unwrap().is_empty(), "same");
    let missing = repo.0.join("missing");
    assert!(git_blob_at(git, &missing, &base, "data").is_err(), "blob error");
    assert!(git_commit_details(git, &missing, &head).is_err(), "details error");
    assert!(git_commit_signature(git, &missing, &head).is_err(), "signature error");
    assert!(git_commits_between(git, &missing, &base, &head).is_err(), "history error");
}
