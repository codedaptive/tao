//! `SilencerSource`: which side a ruff silencer comes from.

/// Where a silencer was written: `Project` in the project's own ruff settings, `Tao` in Tao's rule file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SilencerSource {
    Project,
    Tao,
}
