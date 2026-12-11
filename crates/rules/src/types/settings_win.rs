//! `SettingsWin`: who wins where Tao's ruff rules and the project's own ruff settings disagree.

/// The rule file's top-level `settings_win`: where Tao's ruff rules and the project's own ruff settings disagree,
/// `Project` lets the project's settings win and `Tao` lets Tao's rules win (SPEC-engine-settings). `Project` when
/// the rule file does not say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsWin {
    /// The project's own ruff settings win.
    #[default]
    Project,
    /// Tao's ruff rules win.
    Tao,
}
