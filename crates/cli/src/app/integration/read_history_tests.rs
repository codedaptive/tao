// codechi:test zit
use super::real_clock::real_clock;
use super::real_ports::real_ports;
use super::real_report_ports::real_report_ports;
use super::super::{commit_reads::CommitReads, read_history::read_history, BaselineWorld, RulesWorld};
use super::home::Home;
use report::Oid;
use std::fs;
use ports::{CommitDetails, Person, RepoError};
use std::cell::RefCell;
use std::path::Path;

pub(super) fn id(digit: &str) -> Oid {
    Oid::parse(&digit.repeat(40)).unwrap()
}

pub(super) fn details(parent: Option<&str>) -> CommitDetails {
    let author = Person { name: "Ann".into(), email: "ann@example.org".into(), date: "0 +0000".into() };
    CommitDetails {
        tree: ports::Oid("e".repeat(40)), parents: parent.into_iter().map(|p| ports::Oid(p.into())).collect(),
        author: author.clone(), committer: author, message: "change".into(),
    }
}

#[test]
fn conditions_history_cache() {
    let calls = RefCell::new(Vec::new());
    let reads = CommitReads {
        commits_between: &|_, _, _| Ok(vec![id("a"), id("b"), id("c")]),
        commit_details: &|_, oid| Ok(if *oid == id("a") { details(None) } else { details(Some(id("a").as_str())) }),
        commit_signature: &|_, _| unreachable!(),
        blob_at: &|_, oid, _| {
            calls.borrow_mut().push(oid.clone());
            Ok(Some(b"version = 1\n".to_vec()))
        },
    };
    let steps = read_history(&reads, Path::new("."), "tao.toml", &id("d"), &id("c")).unwrap();
    assert!(!steps[0].merge && steps[0].parent.is_none() && steps[0].parent_file.is_none(), "root");
    assert!(steps[1].parent_file.is_some() && steps[2].parent_file.is_some());
    assert_eq!(*calls.borrow(), [id("a"), id("b"), id("c")], "shared parent");
}

#[test]
fn conditions_history_errors() {
    for case in ["details", "bad-parent", "parent blob", "current blob"] {
        let reads = CommitReads {
            commits_between: &|_, _, _| Ok(vec![id("b")]),
            commit_details: &|_, _| match case {
                "details" => Err(RepoError::Failed { message: "details".into(), exit_status: None }),
                "bad-parent" => Ok(details(Some("bad-parent"))),
                _ => Ok(details(Some(id("a").as_str()))),
            },
            commit_signature: &|_, _| unreachable!(),
            blob_at: &|_, oid, _| match (case, *oid == id("a")) {
                ("parent blob", true) => Err(RepoError::Failed { message: "parent blob".into(), exit_status: None }),
                ("current blob", false) => Err(RepoError::Failed { message: "current blob".into(), exit_status: None }),
                _ => Ok(None),
            },
        };
        let Err(error) = read_history(&reads, Path::new("."), "tao.toml", &id("a"), &id("b")) else { panic!("{case}") };
        assert!(error.to_string().contains(case), "{case}: {error}");
    }
}

#[test]
fn history_keeps_steps_without_parseable_files() {
    let world = RulesWorld::real(real_ports(), real_clock());
    let reads = CommitReads {
        commits_between: world.commits_between, commit_details: world.commit_details,
        commit_signature: world.commit_signature, blob_at: world.blob_at,
    };
    let git = BaselineWorld::real(real_ports(), real_report_ports());
    let repo = Home((git.make_folder)().unwrap());
    let commit = || Oid::parse(&(git.commit_all)(&repo.0).unwrap()).unwrap();
    let base = commit();
    let mut parent = base.clone();
    let name = "tao.toml";
    assert!(read_history(&reads, &repo.0, name, &base, &base).unwrap().is_empty());
    for (case, bytes, valid, parent_valid) in [
        ("missing parent", b"version = 1\n".as_slice(), true, false),
        ("invalid utf8", &[255], false, true),
        ("invalid rule file", b"version = 2\n", false, false),
    ] {
        fs::write(repo.0.join(name), bytes).unwrap();
        let head = commit();
        let steps = read_history(&reads, &repo.0, name, &base, &head).unwrap();
        let step = steps.last().unwrap();
        assert_eq!(step.id, head, "{case}");
        assert_eq!(step.parent.as_ref(), Some(&parent), "{case}");
        assert_eq!((step.file.is_some(), step.parent_file.is_some()), (valid, parent_valid), "{case}");
        assert!(!step.merge, "{case}");
        assert_eq!(step.email, "cctao@localhost", "{case}");
        assert_eq!(step.author, "cctao <cctao@localhost>", "{case}");
        parent = head;
    }
}
