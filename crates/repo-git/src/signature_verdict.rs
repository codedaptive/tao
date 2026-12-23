use ccvcslib::SignatureVerdict as Git;
use ports::SignatureVerdict;

pub(super) fn signature_verdict(value: Git) -> SignatureVerdict {
    match value {
        Git::Good => SignatureVerdict::Good,
        Git::Bad => SignatureVerdict::Bad,
        Git::GoodUnknownValidity => SignatureVerdict::GoodUnknownValidity,
        Git::GoodExpiredSignature => SignatureVerdict::GoodExpiredSignature,
        Git::GoodExpiredKey => SignatureVerdict::GoodExpiredKey,
        Git::GoodRevokedKey => SignatureVerdict::GoodRevokedKey,
        Git::Unsigned => SignatureVerdict::Unsigned,
        Git::CannotCheck(reason) => SignatureVerdict::CannotCheck(reason),
    }
}
