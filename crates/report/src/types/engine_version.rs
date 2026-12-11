//! `EngineVersion`: one engine that ran, the version it reported, if any, and whether engines tested that version.

use rules::Engine;
use serde::Serialize;

/// One engine in a report: its rule-file name, its version text (`null` when the version could not be read) and
/// `tested`: true from `new`, and false when cli hands `with_tested(false)` because the version is newer than every
/// line engines tested. `tested` is crate-private so an entry outside report is built through `new`, then
/// `with_tested`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EngineVersion {
    pub engine: Engine,
    pub version: Option<String>,
    pub(crate) tested: bool,
}
