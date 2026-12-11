//! `RUFF_PROJECT`: the id of the rule the project's own ruff selectors report under.

/// The id of the rule built by `ruff_project_rule`: a finding of a code the project's ruff settings select, and no
/// rule of the rule file checks, is reported under it (SPEC-engine-settings 1).
pub const RUFF_PROJECT: &str = "ruff-project";
