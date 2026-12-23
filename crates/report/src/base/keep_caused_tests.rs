// codechi:test zut
use crate::{Oid, ReportPorts};
use ports::{CommitDetails, Person, RevisionEntryKind};
use ports_fakes::{FakeClock, FakeFiles, FakeRepo};
use rules::{Engine, Finding, Kind, RelPath, RuleFile, Severity};
use std::path::Path;

#[test]
fn keep_caused_reads_base_without_following_links() {
    let top = std::env::temp_dir().join("report-keep-caused-fake");
    let revision = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let base = Oid::parse(revision).unwrap();
    let person = Person { name: "A".into(), email: "a@example.invalid".into(), date: "1700000000 +0000".into() };
    let details = CommitDetails {
        tree: ports::Oid("tree".into()), parents: vec![], author: person.clone(),
        committer: person, message: "base".into(),
    };
    for (name, kind, base_bytes, head_bytes, expected) in [
        ("link at the base reads empty", RevisionEntryKind::Link, &b"target.rs"[..], None, vec![]),
        ("file at the base is read", RevisionEntryKind::File, &b"same\n"[..], Some(&b"same\n"[..]), Vec::<&str>::new()),
    ] {
        let id = ports::Oid(revision.into());
        let repo = FakeRepo::new()
            .with_entries(id.clone(), details.clone(), vec![("link.rs".into(), kind, base_bytes.to_vec())])
            .with_copy(top.clone(), id, vec![], vec![], vec![], vec![]);
        let files = match head_bytes {
            Some(bytes) => FakeFiles::new().with_file(top.join("link.rs"), bytes),
            None => FakeFiles::new().with_link(top.join("link.rs"), "target.rs"),
        };
        let finding = Finding::new(
            "r", (Engine::Clippy, Kind::Quality, Severity::Error), RelPath::new("link.rs"),
            1, None, "violation", "fix",
        );
        let kept = super::keep_caused(
            vec![finding.clone()], &[finding], &RuleFile::new(top.clone()), &top, &base, Path::new(""),
            &ReportPorts { repo: &repo, files: &files, clock: &FakeClock::new(0) },
        ).unwrap();
        let paths: Vec<_> = kept.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, expected, "{name}");
    }
}
