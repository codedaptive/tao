//! `SilencedHit`: one finding the silenced run gave that a rule's reported findings lack.

use rules::RelPath;

/// A hit some silencer took out of rule `rule`'s run, with the code ruff reported it under and the file it is in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SilencedHit {
    /// The id of the rule whose check selects the code.
    pub(crate) rule: String,
    pub(crate) code: String,
    /// Relative to the rule file's folder.
    pub(crate) path: RelPath,
    /// Whether the project's silencers applied to the rule's run (settings_win project, or the `ruff-project` rule):
    /// then the project's entries can explain the hit, else only Tao's.
    pub(crate) project_side: bool,
}
