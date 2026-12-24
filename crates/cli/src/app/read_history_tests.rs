// codechi:test zut
use super::commit_reads::CommitReads;
use super::read_history::read_history;
use ports::{CommitDetails, Person};
use report::Oid;
use std::path::Path;

#[test]
fn read_history_missing_blob_rows() {
    let base = Oid::parse(&"a".repeat(40)).unwrap();
    let head = Oid::parse(&"b".repeat(40)).unwrap();
    for (name, missing, expected) in [
        ("step blob absent", &head, (false, true)),
        ("parent blob absent", &base, (true, false)),
    ] {
        let reads = CommitReads {
            commits_between: &|_, _, _| Ok(vec![head.clone()]),
            commit_details: &|_, _| {
                let person = Person { name: "Bob".into(), email: "bob@example.org".into(), date: "0 +0000".into() };
                Ok(CommitDetails {
                    tree: ports::Oid("c".repeat(40)),
                    parents: vec![ports::Oid(base.as_str().into())],
                    author: person.clone(),
                    committer: person,
                    message: String::new(),
                })
            },
            commit_signature: &|_, _| panic!("unexpected signature lookup"),
            blob_at: &|_, id, _| Ok((id != missing).then(|| b"version = 1\n".to_vec())),
        };
        let steps = read_history(&reads, Path::new("."), "tao.toml", &base, &head).unwrap();
        let [step] = steps.as_slice() else { panic!("{name}: expected one step") };
        assert_eq!((step.file.is_some(), step.parent_file.is_some()), expected, "{name}");
    }
}
