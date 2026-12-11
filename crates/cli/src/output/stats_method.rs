//! `STATS_METHOD`: how `cctao stats` comes by its figures, in its text and its JSON.
//! No sibling ZUT: a const; covered by output/stats_text_tests.rs.

/// The sentence labelling the figures as estimates and saying how they are made (SPEC-savings, cctao stats).
pub(crate) const STATS_METHOD: &str = "These figures are estimates: characters / 4 of the engines' raw output less cctao's answer, an upper bound against reading that output whole.";
