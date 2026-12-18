// codechi:test zut
use super::{commit_pick::CommitPick, commit_step::CommitStep, file_bytes_at_pick::file_bytes_at_pick};
use ccvcslib::VcsError;
use report::Oid;

#[test]
fn reads_step_parent_and_base() {
    let base = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let parent = Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap();
    let head = Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap();
    for (label, has_parent, fail, want) in [
        ("root", false, Some(&parent), Ok(CommitPick::InMerge)),
        ("parent unchanged", true, None, Ok(CommitPick::InMerge)),
        ("step error", true, Some(&head), Err(VcsError::Unavailable)),
        ("parent error", true, Some(&parent), Err(VcsError::Unavailable)),
        ("base error", true, Some(&base), Err(VcsError::Unavailable)),
    ] {
        let step = CommitStep {
            id: head.clone(), parent: has_parent.then(|| parent.clone()), merge: false,
            file: None, parent_file: None, author: String::new(), email: String::new(),
        };
        let got = file_bytes_at_pick(&[step], &base, &|oid| {
            if Some(oid) == fail { return Err(VcsError::Unavailable); }
            Ok((oid != &base).then_some(vec![1]))
        });
        assert_eq!(got, want, "{label}");
    }
}
