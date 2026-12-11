//! `Silencer`: one ruff silencer entry, as SPEC-engine-settings counts it.

use super::SilencerSource;
use std::path::PathBuf;

/// One silencer entry. An ignore-type entry (`ignore`, `extend-ignore`, Tao's `ignore`) has `glob` None and exactly
/// one selector, the entry itself; a per-file entry (`per-file-ignores`, `extend-per-file-ignores`, Tao's
/// `per_file_ignores`) has its glob, the entry, and that glob's selectors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Silencer {
    pub(crate) source: SilencerSource,
    /// The project settings file that wrote it; None for Tao's, whose file is the rule file the caller names.
    pub(crate) file: Option<PathBuf>,
    /// The key as written, relative to the ruff table (`ignore`, `lint.extend-ignore`, `lint.per-file-ignores`);
    /// Tao's are `ignore` or `per_file_ignores`.
    pub(crate) setting: String,
    pub(crate) glob: Option<String>,
    pub(crate) selectors: Vec<String>,
}
