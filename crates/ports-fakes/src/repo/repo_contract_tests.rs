// codechi:test zut
use super::{repo_contract, FakeRepo};
use ports::{
    AddedLines, ChangeKind, ChangedPath, Changes, ChangesSince, CommitDetails, LineRange, Oid,
    RevisionEntryKind, TrackedEntry, WorkTreeState,
};
use std::path::PathBuf;

#[test]
fn fake_repo_contract() {
    repo_contract(|s| {
        #[cfg(windows)]
        let place = PathBuf::from(r"C:\fake\place");
        #[cfg(not(windows))]
        let place = PathBuf::from("/fake/place");
        let mut paths = s.clone();
        paths.untracked = vec![("z.txt".into(), vec![]), ("a.txt".into(), vec![])];
        paths.ignored = vec![
            ("out/tmp/x.o".into(), vec![]),
            ("build/x.o".into(), vec![]),
            ("out/y.o".into(), vec![]),
        ];
        assert_eq!(paths.untracked_paths(), ["z.txt", "a.txt"].map(PathBuf::from));
        assert_eq!(paths.ignored_folders(), ["out/", "build/"]);
        let repo = place.join("repo");
        let base = Oid("1".repeat(40));
        let tip = Oid("b".repeat(40));
        let kinds = Oid("3".repeat(40));
        let details = |tree: &str, parents, message| CommitDetails {
            tree: Oid(tree.repeat(40)),
            parents,
            author: s.person.clone(),
            committer: s.person.clone(),
            message,
        };
        let committed = Changes {
            paths: vec![
                ChangedPath { path: "b.txt".into(), kind: ChangeKind::Added },
                ChangedPath { path: "a.txt".into(), kind: ChangeKind::Changed },
            ],
            patch: Some("+two\n+new\n".into()),
        };
        let mut paths = committed.paths.clone();
        paths.push(ChangedPath { path: "keep.txt".into(), kind: ChangeKind::Changed });
        let working = Changes {
            paths,
            patch: Some("+two\n+three\n+new\n+more\n".into()),
        };
        let tracked = [".gitignore", "a.txt", "b.txt", "keep.txt"].into_iter().map(|name| TrackedEntry {
            path: name.into(),
            kind: RevisionEntryKind::File,
            state: WorkTreeState::CheckedOut,
        }).collect();
        let fake = FakeRepo::new()
            .with_folder(place.join("plain"))
            .with_file(place.join("afile"))
            .with_folder(repo.join("sub"))
            .with_commit(base.clone(), details("a", vec![], s.base_message.clone()), s.base_files.clone())
            .with_commit(tip.clone(), details("b", vec![base.clone()], s.tip_message.clone()), s.tip_files.clone())
            .with_entries(kinds.clone(), details("c", vec![], s.kinds_message.clone()), s.kinds.clone())
            .with_name("kinds", kinds)
            .with_name("base", base.clone())
            .with_copy(repo.clone(), tip.clone(), tracked, s.untracked_paths(), s.ignored_folders(), vec![])
            .with_changes(&repo, ChangesSince::Revision(base.clone()), working)
            .with_changes(&repo, ChangesSince::LastRevision, committed)
            .with_added_lines(&repo, base, vec![
                AddedLines { path: "a.txt".into(), lines: vec![LineRange { start: 2, end: 4 }] },
                AddedLines { path: "b.txt".into(), lines: vec![LineRange { start: 1, end: 2 }] },
            ])
            .with_added_lines(&repo, tip, vec![
                AddedLines { path: "a.txt".into(), lines: vec![LineRange { start: 3, end: 4 }] },
                AddedLines { path: "keep.txt".into(), lines: vec![LineRange { start: 2, end: 3 }] },
            ]);
        (fake, place)
    });
}
