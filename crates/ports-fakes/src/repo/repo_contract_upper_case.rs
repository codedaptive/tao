use ports::{Oid, Repo};
use std::path::Path;

pub(super) fn check_upper_case(r: &impl Repo, repo: &Path, tip: &Oid) {
    let upper = Oid(tip.0.to_ascii_uppercase());
    let details = r.commit_details(repo, &upper);
    assert_eq!(details, r.commit_details(repo, tip), "upper-case tip: commit_details");
    assert!(details.is_ok(), "upper-case tip: commit_details");
    let signature = r.commit_signature(repo, &upper);
    assert_eq!(signature, r.commit_signature(repo, tip), "upper-case tip: commit_signature");
    assert!(signature.is_ok(), "upper-case tip: commit_signature");
}
