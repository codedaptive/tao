// codechi:test zut
use super::signature_verdict::signature_verdict;
use ccvcslib::SignatureVerdict as Git;
use ports::SignatureVerdict;

#[test]
fn maps_signature_verdict() {
    for (input, expected) in [
        (Git::Good, SignatureVerdict::Good),
        (Git::Bad, SignatureVerdict::Bad),
        (Git::GoodUnknownValidity, SignatureVerdict::GoodUnknownValidity),
        (Git::GoodExpiredSignature, SignatureVerdict::GoodExpiredSignature),
        (Git::GoodExpiredKey, SignatureVerdict::GoodExpiredKey),
        (Git::GoodRevokedKey, SignatureVerdict::GoodRevokedKey),
        (Git::Unsigned, SignatureVerdict::Unsigned),
        (Git::CannotCheck("unknown".into()), SignatureVerdict::CannotCheck("unknown".into())),
    ] {
        assert_eq!(signature_verdict(input), expected);
    }
}
