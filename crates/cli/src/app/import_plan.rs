//! `ImportPlan`: everything `cctao import ruff` will write, rename or cut, worked out before anything changes.

use crate::ruff_import::pyproject::RuffCut;
use crate::ruff_import::settings::{ImportRules, RuleFileEdit};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub(crate) struct ImportPlan {
    pub(crate) rules: PathBuf,
    pub(crate) top: PathBuf,
    pub(crate) original: String,
    pub(crate) edit: RuleFileEdit,
    pub(crate) planned: ImportRules,
    pub(crate) settings: PathBuf,
    pub(crate) tao_ruff: Option<(PathBuf, String)>,
    pub(crate) old: PathBuf,
    pub(crate) cut: Option<RuffCut>,
}
