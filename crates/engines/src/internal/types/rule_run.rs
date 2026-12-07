//! `RuleRun`: one rule's outcome with its engine, the characters its check run printed, whether it ran nothing
//! because no file it checks exists, why it is not available when it is not, and the files its check run checked.

use super::NotAvailableCause;
use rules::{Engine, RelPath, RuleOutcome};

/// One rule of a rule file as it was run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleRun {
    /// The rule's id.
    pub rule: String,
    /// The rule's engine.
    pub engine: Engine,
    /// What the run came to.
    pub outcome: RuleOutcome,
    /// `Some(n)`: the rule's check run, or its group's shared run (`run_group`) counted on it, ran and printed n
    /// characters, stdout plus stderr, each read as lossy UTF-8 and counted in chars; `Some(0)` when it printed
    /// nothing. A check the engine's run said it does not know is `NotAvailable` after its counted run, so it is `Some`
    /// unless that run was counted on another rule or on none. `None`: its engine made no counted run (an engine not
    /// available, a check refused or found unknown before its run, a run that could not start or timed out, or a rule
    /// that ran nothing because no file it checks exists), or its shared run was counted on another rule of its group,
    /// or on none because it settled only watch rules.
    pub raw_chars: Option<usize>,
    /// `Some(why)`: the rule ran nothing because no file it checks exists, and `why` says which case (its paths match
    /// no file of the rule file's folder, or none of the files is one its engine checks). Its outcome is then `Findings` with none and
    /// `raw_chars` is `None`; the flag keeps it from reading as plain clean, and the report decides what it is called.
    /// `None`: the rule had files to check, or stopped for another reason its outcome gives.
    pub no_files: Option<String>,
    /// `Some(cause)` exactly when `outcome` is `RuleOutcome::NotAvailable`: whether a program installing its engine
    /// supplies is not on PATH, another program it runs is not, the installed engine does not know its check, a clippy
    /// rule has no `Cargo.toml` at or above its folder, or another reason (`NotAvailableCause`). The why text stays in
    /// the outcome. `None` for every other outcome.
    pub not_available_cause: Option<NotAvailableCause>,
    /// `Some(files)`: the files the rule's check run checked, relative to the rule file's folder, sorted, no
    /// duplicates, as engines chose them (the rule's scope and its engine's file types; for an engine with no per-file
    /// list, those the scope and the engine's file types select). In a shared group run, the rule its run is counted
    /// on (`raw_chars` Some) holds the union of every member's listed files, a superset of what the counted run
    /// checked; the others hold their own. `Some(empty)` when the rule ran nothing (its paths match no file,
    /// `no_files` set, not available, refused, or the rule file's folder could not be resolved). `None` when not
    /// known (from `new`, or git could not list a resolved folder; cargo-audit lists its Cargo.lock from disk whatever
    /// git lists), so a caller counts the run as new. The paths are listed, not hashed.
    pub files: Option<Vec<RelPath>>,
}
