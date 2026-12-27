// codechi:test zit
use super::support::{fresh_root, git};
use crate::GitRepo;
use ports::{Oid, Person, Repo, RepoError};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

fn with_repo(label: &str, test: impl FnOnce(&Path, &Path, &Oid)) {
    let (_place, root) = fresh_root(label);
    let repo = root.join("repo");
    fs::create_dir(&repo).unwrap();
    fs::create_dir(repo.join("d")).unwrap();
    fs::create_dir(root.join("outside")).unwrap();
    let person = Person {
        name: "Tao Test".into(), email: "tao@example.com".into(), date: "1700000000 +0000".into(),
    };
    git(&root, &repo, &person, &["init"]);
    fs::write(repo.join("a.txt"), b"stored\n").unwrap();
    fs::write(repo.join("d").join("inside.txt"), b"inside\n").unwrap();
    git(&root, &repo, &person, &["add", "-A"]);
    git(&root, &repo, &person, &["commit", "-m", "base"]);
    let id = Oid(git(&root, &repo, &person, &["rev-parse", "HEAD"]));
    test(&root, &repo, &id);
}

#[test]
fn read_no_follow_at_revision_probes_once_per_top_and_full_id() {
    with_repo("probe-through-repo", |root, repo, id| {
        let short = Oid(id.0[..12].to_owned());
        for (label, dir, revision, cached) in [
            ("full top", repo.to_path_buf(), id, true),
            ("full subfolder", repo.join("d"), id, true),
            ("short id", repo.to_path_buf(), &short, false),
            ("outside", root.join("outside"), id, false),
        ] {
            let r = GitRepo::default();
            for _ in 0..3 {
                let answer = r.read_no_follow_at_revision(&dir, revision, "a.txt");
                assert_eq!(answer, GitRepo::default().read_no_follow_at_revision(&dir, revision, "a.txt"), "{label}");
                if label == "full top" {
                    assert_eq!(answer, Ok(Some(b"stored\n".to_vec())), "{label}");
                }
            }
            let tops = if cached { HashMap::from([(dir.clone(), repo.to_path_buf())]) } else { HashMap::new() };
            let probed = if cached { HashSet::from([(repo.to_path_buf(), id.0.clone())]) } else { HashSet::new() };
            assert_eq!(*r.1.tops.lock().unwrap(), tops, "{label}: tops");
            assert_eq!(*r.1.probed.lock().unwrap(), probed, "{label}: probed");
        }
    });
}

#[test]
fn init_forgets_the_kept_tops() {
    with_repo("forget-tops-through-init", |root, repo, id| {
        for (label, succeeds) in [("nested init", true), ("failing init", false)] {
            let nest = repo.join(if succeeds { "nest" } else { "other" });
            fs::create_dir(&nest).unwrap();
            let r = GitRepo::default();
            assert_eq!(r.read_no_follow_at_revision(&nest, id, "a.txt"), Ok(Some(b"stored\n".to_vec())), "{label}");
            assert_eq!(*r.1.tops.lock().unwrap(), HashMap::from([(nest.clone(), repo.to_path_buf())]), "{label}: before init");
            if succeeds {
                assert_eq!(r.init(&nest), Ok(()), "{label}");
            } else {
                assert_eq!(r.init(&root.join("missing")), Err(RepoError::NotAWorkingCopy), "{label}");
            }
            assert!(r.1.tops.lock().unwrap().is_empty(), "{label}: after init");
            assert_eq!(*r.1.probed.lock().unwrap(), HashSet::from([(repo.to_path_buf(), id.0.clone())]), "{label}: retained probes");
            if succeeds {
                assert_eq!(r.read_no_follow_at_revision(&nest, id, "a.txt"), Ok(None), "{label}: unknown outer tip");
                let fresh_top = GitRepo::default().top(&nest).unwrap();
                assert_eq!(fresh_top, nest, "{label}: fresh top");
                assert_eq!(*r.1.tops.lock().unwrap(), HashMap::from([(nest.clone(), fresh_top)]), "{label}: after read");
            }
        }
    });
}
