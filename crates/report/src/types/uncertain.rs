use rules::{Engine, RelPath};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Uncertain {
    pub rule: String,
    pub engine: Engine,
    pub path: RelPath,
    pub why: String,
}
