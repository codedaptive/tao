//! `no_script`: an engine's no-file outcome, when no listed file is one its rule applies to.

use crate::types::Stop;
use rules::{RelPath, Rule};
use std::path::PathBuf;

/// Why a rule ran nothing when cctao hands its engine the files and none is one the engine checks.
const NO_ENGINE_FILE_WHY: &str = "no file its engine checks";

pub(crate) fn no_script(rule: &Rule, scripts: &[PathBuf]) -> Option<Stop> {
    if scripts.iter().any(|script| rule.applies(&RelPath::from_path(script))) {
        return None;
    }
    Some(Stop::NoFiles { why: NO_ENGINE_FILE_WHY.to_string() })
}
