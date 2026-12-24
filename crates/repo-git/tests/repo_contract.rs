// codechi:test zit
use ports::{AddedLines, LineRange, NestedPin, Oid, Person, Repo, RepoError, RevisionEntryKind};
use ports_fakes::{repo_contract, RepoScenario};
use repo_git::GitRepo;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

struct Place(PathBuf);

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn git_repo_contract() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let path = std::env::temp_dir().join(format!("repo-git-{}-{nonce}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let place = Place(path);
    let root = program_path::strip_verbatim_disk(&place.0.canonicalize().unwrap());
    let repo = root.join("repo");
    let mut person = None;
    repo_contract(|scenario| {
        populate(&root, scenario);
        person = Some(scenario.person.clone());
        (GitRepo::default(), root.clone())
    });
    let r = GitRepo::default();
    let kinds = r.resolve_revision(&repo, "kinds").unwrap().unwrap();
    let expected = r.file_bytes_at_revision(&repo, &kinds, "a\0b");
    assert!(expected.is_err(), "{expected:?}");
    assert_eq!(r.read_no_follow_at_revision(&repo, &kinds, "a\0b"), expected);
    let tip = r.resolve_revision(&repo, "HEAD").unwrap().unwrap();
    let base = r.resolve_revision(&repo, "base").unwrap().unwrap();
    let person = person.unwrap();
    check_short_ids(&r, &repo, &kinds);
    check_unknown_commit(&r, &root, &repo, &tip);
    check_outside(&r, &root);
    check_replace_and_graft(&r, &root, &repo, &base, &tip, &person);
    check_gitlink(&r, &root, &repo, &tip, &person);
}

fn populate(root: &Path, scenario: &RepoScenario) {
    let repo = root.join("repo");
    fs::create_dir(&repo).unwrap();
    fs::write(root.join("empty-config"), b"").unwrap();
    let person = &scenario.person;
    git(root, &repo, person, &["init"]);
    let kinds_src = root.join("kinds-src");
    fs::create_dir(&kinds_src).unwrap();
    for (path, kind, bytes) in &scenario.kinds {
        let (mode, id) = match kind {
            RevisionEntryKind::NestedRepository => ("160000", String::from_utf8(bytes.clone()).unwrap()),
            _ => {
                let source = kinds_src.join(path);
                fs::create_dir_all(source.parent().unwrap()).unwrap();
                fs::write(&source, bytes).unwrap();
                let mode = match kind {
                    RevisionEntryKind::File => "100644",
                    RevisionEntryKind::ExecutableFile => "100755",
                    RevisionEntryKind::Link => "120000",
                    RevisionEntryKind::NestedRepository => unreachable!(),
                };
                (mode, git(root, &repo, person, &["hash-object", "-w", source.to_str().unwrap()]))
            }
        };
        git(root, &repo, person, &["update-index", "--add", "--cacheinfo", &format!("{mode},{id},{path}")]);
    }
    let tree = git(root, &repo, person, &["write-tree"]);
    let commit = git(root, &repo, person, &["commit-tree", &tree, "-m", &scenario.kinds_message]);
    git(root, &repo, person, &["update-ref", "refs/heads/kinds", &commit]);
    git(root, &repo, person, &["read-tree", "--empty"]);
    write_files(&repo, &scenario.base_files);
    git(root, &repo, person, &["add", "-A"]);
    git(root, &repo, person, &["commit", "-m", &scenario.base_message]);
    git(root, &repo, person, &["branch", "base"]);
    git(root, &repo, person, &["rm", "-r", "--", "."]);
    write_files(&repo, &scenario.tip_files);
    git(root, &repo, person, &["add", "-A"]);
    git(root, &repo, person, &["commit", "-m", &scenario.tip_message]);
    fs::create_dir(root.join("plain")).unwrap();
    fs::write(root.join("afile"), b"").unwrap();
    fs::create_dir(repo.join("sub")).unwrap();
    write_files(&repo, &scenario.work_files);
    write_files(&repo, &scenario.untracked);
    write_files(&repo, &scenario.ignored);
}

fn write_files(repo: &Path, files: &[(String, Vec<u8>)]) {
    for (name, bytes) in files {
        let path = repo.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
}

fn git(root: &Path, dir: &Path, person: &Person, args: &[&str]) -> String {
    let mut command = procio::Cmd::new("git");
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            command.env_remove.push(key);
        }
    }
    command.cwd = Some(dir.to_owned());
    command.env = vec![
        ("HOME".into(), root.into()),
        ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
        ("GIT_CONFIG_GLOBAL".into(), root.join("empty-config").into()),
        ("GIT_AUTHOR_NAME".into(), person.name.as_str().into()),
        ("GIT_AUTHOR_EMAIL".into(), person.email.as_str().into()),
        ("GIT_AUTHOR_DATE".into(), person.date.as_str().into()),
        ("GIT_COMMITTER_NAME".into(), person.name.as_str().into()),
        ("GIT_COMMITTER_EMAIL".into(), person.email.as_str().into()),
        ("GIT_COMMITTER_DATE".into(), person.date.as_str().into()),
    ];
    command.args = ["-c", "commit.gpgsign=false", "-c", "init.defaultBranch=main"]
        .into_iter()
        .chain(args.iter().copied())
        .map(Into::into)
        .collect();
    let output = procio::run(&command, &host::SystemClock::default())
        .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
    assert!(output.code == Some(0), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim_end_matches('\n').to_owned()
}

fn check_short_ids(r: &GitRepo, repo: &Path, kinds: &Oid) {
    let short = Oid(kinds.0[..12].to_owned());
    let tree = r.commit_details(repo, kinds).unwrap().tree;
    let short_tree = Oid(tree.0[..12].to_owned());
    let unknown = Oid("deadbeefdead".into());
    for (label, id, path, expected) in [
        ("short id", &short, "f.txt", Ok(Some(b"plain\n".to_vec()))),
        ("short tree id", &short_tree, "f.txt", Ok(None)),
    ] {
        assert_eq!(r.read_no_follow_at_revision(repo, id, path), expected, "{label}");
    }
    let expected = r.file_bytes_at_revision(repo, &unknown, ".");
    assert!(matches!(expected, Err(RepoError::Failed { .. })), "unknown short id: {expected:?}");
    assert_eq!(r.read_no_follow_at_revision(repo, &unknown, "f.txt"), expected, "unknown short id");
    for (label, path) in [("empty path", ""), ("/-ending path", "dir/"), ("/-ending file", "f.txt/")] {
        assert_eq!(r.read_no_follow_at_revision(repo, kinds, path), Ok(None), "{label}");
    }
}

fn check_unknown_commit(r: &GitRepo, root: &Path, repo: &Path, tip: &Oid) {
    let unknown = Oid("4".repeat(40));
    let rows = [
        ("unknown commit: commit_details", r.commit_details(repo, &unknown).map(|_| ())),
        ("unknown commit: commit_signature", r.commit_signature(repo, &unknown).map(|_| ())),
        ("unknown commit: commits_between", r.commits_between(repo, &unknown, tip).map(|_| ())),
        ("unknown commit: make_working_copy_at", r.make_working_copy_at(repo, &unknown, &root.join("unknown-copy"))),
    ];
    for (label, result) in rows {
        assert!(matches!(result, Err(RepoError::Failed { .. })), "{label}: {result:?}");
    }
}

fn check_outside(r: &GitRepo, root: &Path) {
    let rows = [
        ("outside: resolve_revision", r.resolve_revision(root, "HEAD").map(|_| ())),
        ("outside: tracked_entries", r.tracked_entries(root).map(|_| ())),
        ("outside: untracked_entries", r.untracked_entries(root).map(|_| ())),
        ("outside: ignored_folders", r.ignored_folders(root).map(|_| ())),
        ("outside: nested_repository_pins", r.nested_repository_pins(root).map(|_| ())),
    ];
    for (label, result) in rows {
        assert_eq!(result, Err(RepoError::NotAWorkingCopy), "{label}");
    }
}

fn check_replace_and_graft(r: &GitRepo, root: &Path, repo: &Path, base: &Oid, tip: &Oid, person: &Person) {
    let graft = repo.join(git(root, repo, person, &["rev-parse", "--git-path", "info/grafts"]));
    for mode in ["replace", "graft"] {
        if mode == "replace" {
            git(root, repo, person, &["replace", &tip.0, &base.0]);
        } else {
            fs::create_dir_all(graft.parent().unwrap()).unwrap();
            fs::write(&graft, format!("{}\n", tip.0)).unwrap();
        }
        assert_eq!(r.resolve_revision(repo, "HEAD~1"), Ok(Some(base.clone())), "{mode}: resolve_revision");
        assert_eq!(r.commits_between(repo, base, tip), Ok(vec![tip.clone()]), "{mode}: commits_between");
        let details = r.commit_details(repo, tip).unwrap_or_else(|e| panic!("{mode}: commit_details: {e}"));
        assert_eq!(details.parents, [base.clone()], "{mode}: commit_details parents");
        assert_eq!(details.message, "tip\n", "{mode}: commit_details message");
        let bytes = Ok(Some(b"one\ntwo\n".to_vec()));
        assert_eq!(r.file_bytes_at_revision(repo, tip, "a.txt"), bytes, "{mode}: file_bytes_at_revision");
        assert_eq!(r.read_no_follow_at_revision(repo, tip, "a.txt"), bytes, "{mode}: read_no_follow_at_revision");
        assert_eq!(
            r.added_lines(repo, tip, &["a.txt".into()]),
            Ok(vec![AddedLines { path: "a.txt".into(), lines: vec![LineRange { start: 3, end: 4 }] }]),
            "{mode}: added_lines"
        );
        if mode == "replace" {
            git(root, repo, person, &["replace", "-d", &tip.0]);
        } else {
            fs::remove_file(&graft).unwrap();
        }
    }
}

fn check_gitlink(r: &GitRepo, root: &Path, repo: &Path, tip: &Oid, person: &Person) {
    git(root, repo, person, &["update-index", "--add", "--cacheinfo", &format!("160000,{},pinned", tip.0)]);
    assert_eq!(
        r.nested_repository_pins(repo),
        Ok(vec![NestedPin { path: "pinned".into(), revision: tip.clone() }]),
        "gitlink"
    );
}
