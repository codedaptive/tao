//! `ImportPlan`: everything `cctao import ruff` will write, rename or cut, worked out before anything changes.

use crate::ruff_import::pyproject::RuffCut;
use crate::ruff_import::settings::{ImportRules, RuleFileEdit};
use std::path::PathBuf;

/// What `plan_import` found and decided, every path absolute when the rule file's path is.
#[derive(Debug, Clone)]
pub(crate) struct ImportPlan {
    /// The rule file.
    pub(crate) rules: PathBuf,
    /// The repository's top.
    pub(crate) top: PathBuf,
    /// The rule file's text before the import, put back when a later write fails.
    pub(crate) original: String,
    /// The rule file's text after the import, and what was added.
    pub(crate) edit: RuleFileEdit,
    /// The rules added, the params and `config` gained and the silencer entries not carried.
    pub(crate) planned: ImportRules,
    /// The project's ruff settings file.
    pub(crate) settings: PathBuf,
    /// The other ruff settings files in the settings file's folder, which ruff does not read; left in place.
    pub(crate) not_read: Vec<PathBuf>,
    /// `tao-ruff.toml` beside the rule file and its text; None when the settings hold nothing else.
    pub(crate) tao_ruff: Option<(PathBuf, String)>,
    /// Where the settings go: `<settings>.old`, or `pyproject.toml.ruff.old` beside a `pyproject.toml`.
    pub(crate) old: PathBuf,
    /// pyproject.toml's ruff tables cut out; None for `.ruff.toml` and `ruff.toml`, which are renamed.
    pub(crate) cut: Option<RuffCut>,
}
