use super::{Engine, Kind, RelPath, Severity};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub rule: String,
    pub engine: Engine,
    pub kind: Kind,
    pub severity: Severity,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    pub path: RelPath,
    pub line: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub col: Option<u32>,
    pub what: String,
    pub fix: String,
    #[serde(default)]
    pub library: Option<String>,
    #[serde(default)]
    pub sample: Option<String>,
}
