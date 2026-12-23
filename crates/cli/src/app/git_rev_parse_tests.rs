// codechi:test zut
use super::git_rev_parse::git_rev_parse;
use ports::{Oid, RepoError};
use ports_fakes::FakeRepo;
use std::path::Path;

#[test]
fn git_rev_parse_rows() {
    let repo = FakeRepo::new()
        .with_copy("good".into(), Oid("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()), vec![], vec![], vec![], vec![])
        .with_copy("bad".into(), Oid("not-hex".into()), vec![], vec![], vec![], vec![]);
    for (row, dir, name, expected) in [
        ("copy head", "good", "HEAD", Ok(Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"))),
        ("unknown name", "good", "unknown", Ok(None)),
        (
            "malformed resolved revision", "bad", "HEAD",
            Err(RepoError::Failed { message: "git named not-hex, not a commit id".into(), exit_status: None }),
        ),
        ("outside any copy", "outside", "HEAD", Err(RepoError::NotAWorkingCopy)),
    ] {
        let actual = git_rev_parse(&repo, Path::new(dir), name);
        assert_eq!(actual.as_ref().map(|id| id.as_ref().map(report::Oid::as_str)), expected.as_ref().copied(), "{row}");
    }
}
