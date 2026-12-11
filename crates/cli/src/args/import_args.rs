//! `ImportArgs`: the flags of `cctao import ruff`.

use std::path::PathBuf;

use super::ImportMode;

/// `import ruff [--rules <path>] [--dry-run | --restore]`: `rules` is the `--rules` path (`None` when not given), and
/// `mode` what the command does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportArgs {
    pub rules: Option<PathBuf>,
    pub mode: ImportMode,
}
