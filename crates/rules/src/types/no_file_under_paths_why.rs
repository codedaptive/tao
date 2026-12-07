//! `NO_FILE_UNDER_PATHS_WHY`: the why for a rule none of whose files lies under the paths given.

/// The why for engines and report to give a rule none of whose files lies under the paths given to `cctao check`: the
/// rule is not run, so its outcome is not applicable rather than clean, since nothing was checked.
pub const NO_FILE_UNDER_PATHS_WHY: &str = "no file of the rule under the paths given";
