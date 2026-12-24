// codechi:test zit
use ports::{Oid, Person, Repo, RepoError};
use repo_git::GitRepo;
use std::fs;
use std::path::{Path, PathBuf};
use support::{fresh_root, git};

mod support;

fn person() -> Person {
    Person {
        name: "Tao Test".into(),
        email: "tao@example.com".into(),
        date: "1700000000 +0000".into(),
    }
}

fn init_repo(root: &Path, person: &Person) -> PathBuf {
    let repo = root.join("repo");
    fs::create_dir(&repo).unwrap();
    git(root, &repo, person, &["init"]);
    repo
}

#[test]
fn git_repo_reads_stored_bytes_under_textconv() {
    let (_place, root) = fresh_root("textconv");
    let person = person();
    let repo = init_repo(&root, &person);
    git(&root, &repo, &person, &["config", "diff.conv.textconv", "sed s/stored/converted/"]);
    fs::write(repo.join(".gitattributes"), b"*.txt diff=conv\n").unwrap();
    fs::write(repo.join("f.txt"), b"stored\n").unwrap();
    git(&root, &repo, &person, &["add", "-A"]);
    git(&root, &repo, &person, &["commit", "-m", "one"]);
    let head = Oid(git(&root, &repo, &person, &["rev-parse", "HEAD"]));
    assert_eq!(git(&root, &repo, &person, &["cat-file", "--textconv", "HEAD:f.txt"]), "converted");

    let r = GitRepo::default();
    let rows = [
        ("file_bytes_at_revision", r.file_bytes_at_revision(&repo, &head, "f.txt")),
        ("read_no_follow_at_revision", r.read_no_follow_at_revision(&repo, &head, "f.txt")),
    ];
    for (label, result) in rows {
        assert_eq!(result, Ok(Some(b"stored\n".to_vec())), "{label}");
    }
}

#[test]
fn git_repo_broken_head_is_not_a_working_copy() {
    let (_place, root) = fresh_root("broken-head");
    let repo = init_repo(&root, &person());
    let r = GitRepo::default();
    assert!(r.top(&repo).is_ok());
    fs::write(repo.join(".git/HEAD"), b"garbage\n").unwrap();
    assert_eq!(r.top(&repo), Err(RepoError::NotAWorkingCopy));
}
