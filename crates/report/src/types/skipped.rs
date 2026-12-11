use rules::{Engine, RelPath};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Skipped {
    pub rule: String,
    pub engine: Engine,
    pub path: RelPath,
    pub why: String,
}
