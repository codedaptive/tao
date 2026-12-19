#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignatureVerdict {
    Good,
    Bad,
    GoodUnknownValidity,
    GoodExpiredSignature,
    GoodExpiredKey,
    GoodRevokedKey,
    CannotCheck(String),
    Unsigned,
}
