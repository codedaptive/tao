use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OverrideInForce {
    pub setting: String,
    pub file: String,
}
