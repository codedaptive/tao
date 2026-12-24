use ports::{Oid, Repo};
use std::path::Path;

pub(super) fn check_upper_case(r: &impl Repo, repo: &Path, base: &Oid, tip: &Oid) {
    let upper = Oid(tip.0.to_ascii_uppercase());
    let details = r.commit_details(repo, &upper);
    assert_eq!(details, r.commit_details(repo, tip), "upper-case tip: commit_details");
    assert!(details.is_ok(), "upper-case tip: commit_details");
    let signature = r.commit_signature(repo, &upper);
    assert_eq!(signature, r.commit_signature(repo, tip), "upper-case tip: commit_signature");
    assert!(signature.is_ok(), "upper-case tip: commit_signature");
    let commits = r.commits_between(repo, base, &upper);
    assert_eq!(commits, r.commits_between(repo, base, tip), "upper-case tip: commits_between");
    assert!(commits.is_ok_and(|ids| !ids.is_empty()), "upper-case tip: expected commits");
    let bytes = r.file_bytes_at_revision(repo, &upper, "a.txt");
    assert_eq!(bytes, r.file_bytes_at_revision(repo, tip, "a.txt"), "upper-case tip: a.txt");
    assert!(bytes.is_ok(), "upper-case tip: file_bytes_at_revision");
}
