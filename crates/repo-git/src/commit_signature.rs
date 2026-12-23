use super::signature_verdict::signature_verdict;
use ports::CommitSignature;

pub(super) fn commit_signature(value: ccvcslib::CommitSignature) -> CommitSignature {
    CommitSignature {
        verdict: signature_verdict(value.verdict),
        signer: value.signer,
        key: value.key,
    }
}
