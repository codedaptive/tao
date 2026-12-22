// codechi:test rit
//! Unit tests for approval_verdict.rs: each `by`, each signature verdict, emails in either case.

use super::approval_verdict::approval_verdict;
use ccvcslib::{CommitSignature, SignatureVerdict};
use rules::ApprovalsBy;

fn signed(verdict: SignatureVerdict, signer: Option<&str>) -> Option<CommitSignature> {
    Some(CommitSignature { verdict, signer: signer.map(str::to_string), key: None })
}

#[test]
fn approval_verdict_verifies_the_approvers_commit_and_says_why_not() {
    use ApprovalsBy::{Author, Signature};
    use SignatureVerdict::*;
    const ANN: &str = "ann@example.org";
    const NO_GOOD: Option<&str> = Some("no good signature");
    let rows: Vec<(&str, ApprovalsBy, &str, Option<CommitSignature>, Option<&str>)> = vec![
        ("author is the approver", Author, ANN, None, None),
        ("author in another case", Author, "Ann@Example.ORG", None, None),
        ("author is someone else", Author, "bob@example.org", None, Some("author bob@example.org is not the approver ann@example.org")),
        ("author ignores a signature", Author, ANN, signed(Bad, Some(ANN)), None),
        ("no signature read", Signature, ANN, None, NO_GOOD),
        ("good, signer Name <email>", Signature, "bob@example.org", signed(Good, Some("Ann <ANN@example.org>")), None),
        ("good, signer a bare email", Signature, ANN, signed(Good, Some("ann@EXAMPLE.org")), None),
        ("good, another signer", Signature, ANN, signed(Good, Some("Bob <bob@example.org>")), Some("signed by Bob <bob@example.org>, not the approver ann@example.org")),
        ("good, signer with no email", Signature, ANN, signed(Good, Some("Ann")), Some("signed by Ann, not the approver ann@example.org")),
        ("good, no signer", Signature, ANN, signed(Good, None), NO_GOOD),
        ("unknown validity", Signature, ANN, signed(GoodUnknownValidity, Some(ANN)), NO_GOOD),
        ("expired signature", Signature, ANN, signed(GoodExpiredSignature, Some(ANN)), NO_GOOD),
        ("expired key", Signature, ANN, signed(GoodExpiredKey, Some(ANN)), NO_GOOD),
        ("revoked key", Signature, ANN, signed(GoodRevokedKey, Some(ANN)), NO_GOOD),
        ("bad", Signature, ANN, signed(Bad, Some(ANN)), NO_GOOD),
        ("cannot check", Signature, ANN, signed(CannotCheck("gpg: no key".to_string()), Some(ANN)), NO_GOOD),
        ("unsigned", Signature, ANN, signed(Unsigned, None), NO_GOOD),
    ];
    for (name, by, author, signature, expected) in rows {
        let why = approval_verdict(by, ANN, author, signature.as_ref());
        assert_eq!(why.as_deref(), expected, "{name}");
    }
}
