use super::SignatureVerdict;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitSignature {
    pub verdict: SignatureVerdict,
    pub signer: Option<String>,
    pub key: Option<String>,
}
