// codechi:test zut
use super::commit_signature::commit_signature;

#[test]
fn maps_commit_signature() {
    for (input, expected) in [
        (
            ccvcslib::CommitSignature { verdict: ccvcslib::SignatureVerdict::Unsigned, signer: None, key: None },
            ports::CommitSignature { verdict: ports::SignatureVerdict::Unsigned, signer: None, key: None },
        ),
        (
            ccvcslib::CommitSignature {
                verdict: ccvcslib::SignatureVerdict::Good,
                signer: Some("S".into()), key: Some("K".into()),
            },
            ports::CommitSignature {
                verdict: ports::SignatureVerdict::Good,
                signer: Some("S".into()), key: Some("K".into()),
            },
        ),
    ] {
        assert_eq!(commit_signature(input), expected);
    }
}
