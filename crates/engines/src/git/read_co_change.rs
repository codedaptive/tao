//! `read_co_change`: a git `co_change` rule's params, checked and read.

use super::{read_globs, CoChange};
use crate::ParamError;
use serde_json::{Map, Value};

/// Reads `changed` then `with`, each a non-empty list of globs read by `read_globs`; the first one missing or wrong is
/// `Bad`. Other keys are left to the caller.
pub(crate) fn read_co_change(params: &Map<String, Value>) -> Result<CoChange, ParamError> {
    let (_, changed) = read_globs(params, "changed")?;
    let (with_globs, with) = read_globs(params, "with")?;
    Ok(CoChange { changed, with, with_globs })
}
