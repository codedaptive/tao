use super::Oid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestedPin {
    pub path: String,
    pub revision: Oid,
}
