//! `shares_with`: whether two rules can be answered by one shared run of their engine.

use crate::entry::{Params, Reach, Threshold};
use crate::entry_of::entry_of;
use crate::ruff::{ruff_selects, RUFF_PROJECT};
use rules::{Engine, Rule};

/// True when one run of the engine over both checks gives each rule exactly the hits it would get alone. Both rules
/// must name the same engine and `config`, their params must agree (`params_share`; clippy's `allow` is a param and
/// changes what the run reports) and must not reach the engine through a temporary file (`writes_temp_params`); then
/// by engine:
/// - Clippy: the checks are equal (one check, one run, the same reading), or neither is `warnings`, which reads every
///   warning, so another rule's `--warn` would add to it.
/// - Ruff: never when either is `ruff-project` (`RUFF_PROJECT`): under `settings_win = "tao"` its run is on the
///   project's own settings and the Tao rules' on the stripped copy, two commands that one shared run cannot answer.
///   Otherwise the checks are equal, or neither selects RUF100, they do not overlap (`ruff_overlap`) and they do not split
///   an incompatible pair (`ruff_splits_a_pair`). RUF100 (unused noqa) calls a `# noqa: E711` unused or
///   "non-enabled" by whether E711 is selected, so its answer depends on the other checks in the run.
/// - SwiftLint: the checks are equal, or neither is `superfluous_disable_command`, which judges a
///   `swiftlint:disable` comment against the rules that are running.
/// - AstGrep: the checks name the same YAML, the rules carry the same YAML text (`embedded_text`: a set rule's YAML,
///   None for a repository rule) and it takes no params. A hit carries no rule file, so different YAMLs cannot be
///   told apart in one output, and a YAML that takes params is filled per rule.
/// - ShellCheck: never. The shared run finds each rule's own check run by its pick argument (`pick_at`), and
///   shellcheck's check run carries none (the check is never passed), so a group would run it as a helper command
///   and count it on no rule.
/// - Git: never. A git rule reads the change for itself, so there is no run to share.
/// - Tessera, and every engine with no arm of its own: never, so a new engine runs alone until it is named here.
pub(crate) fn shares_with(a: &Rule, b: &Rule) -> bool {
    if a.engine != b.engine || a.config != b.config || !params_share(a, b) || writes_temp_params(a) {
        return false;
    }
    if a.id == RUFF_PROJECT || b.id == RUFF_PROJECT {
        return false;
    }
    match a.engine {
        Engine::Clippy => a.check == b.check || (a.check != "warnings" && b.check != "warnings"),
        Engine::Ruff => {
            a.check == b.check
                || !(ruff_selects(&a.check, "RUF100")
                    || ruff_selects(&b.check, "RUF100")
                    || ruff_overlap(&a.check, &b.check)
                    || ruff_splits_a_pair(&a.check, &b.check))
        }
        Engine::SwiftLint => {
            a.check == b.check || (a.check != "superfluous_disable_command" && b.check != "superfluous_disable_command")
        }
        Engine::AstGrep => a.check == b.check && a.embedded_text == b.embedded_text && a.params.is_empty(),
        Engine::ShellCheck => false,
        Engine::Git => false,
        Engine::Tessera => false,
        // An engine with no arm here runs alone.
        _ => false,
    }
}

/// True when either `--select` list selects a part of the other: some part is `ALL`, or some non-empty part is a
/// string prefix of a part of the other list (`ruff_selects` on each part). Overlapping selections could make one
/// rule see a code, or a remap warning, that only the other rule's check turned on.
fn ruff_overlap(a: &str, b: &str) -> bool {
    b.split(',').any(|part| ruff_selects(a, part)) || a.split(',').any(|part| ruff_selects(b, part))
}

/// The rule pairs ruff 0.17.4 calls incompatible. Selecting both, it keeps one and drops the other:
/// "`incorrect-blank-line-before-class` (D203) and `blank-line-before-class` (D211) are incompatible. Ignoring
/// `incorrect-blank-line-before-class`." and "`multi-line-summary-first-line` (D212) and
/// `multi-line-summary-second-line` (D213) are incompatible. Ignoring `multi-line-summary-second-line`." So a run
/// whose union selects both can drop findings one rule gets alone.
const RUFF_INCOMPATIBLE_PAIRS: [(&str, &str); 2] = [("D203", "D211"), ("D212", "D213")];

/// True when, for some incompatible pair, the union of the two `--select` lists selects both codes and at least one
/// list selects exactly one of them. A list that selects both alone (`D`) already gets ruff's own pick in its own run,
/// so a union adding nothing to the pair changes nothing.
fn ruff_splits_a_pair(a: &str, b: &str) -> bool {
    RUFF_INCOMPATIBLE_PAIRS.iter().any(|&(x, y)| {
        let union_selects = |code| ruff_selects(a, code) || ruff_selects(b, code);
        let splits = |check| ruff_selects(check, x) != ruff_selects(check, y);
        union_selects(x) && union_selects(y) && (splits(a) || splits(b))
    })
}

/// True when the params of `a` and `b` can go to one run. For an entry whose thresholds reach it by `Reach::Dir` (one
/// folder, set in the environment, serves the whole shared run), the params other than the thresholds must be equal,
/// and each threshold must agree (`threshold_agrees`). For every other entry the params must be equal whole.
fn params_share(a: &Rule, b: &Rule) -> bool {
    let Params::Thresholds { thresholds, reach: Reach::Dir { .. }, .. } = entry_of(a.engine).params else {
        return a.params == b.params;
    };
    let others = |rule: &Rule| {
        let mut params = rule.params.clone();
        for threshold in thresholds {
            params.remove(threshold.name);
        }
        params
    };
    others(a) == others(b) && thresholds.iter().all(|threshold| threshold_agrees(threshold, a, b))
}

/// True when `threshold` lets `a` and `b` share one run: both set it to the same value, neither sets it, or one sets
/// it and the other's check is not the threshold's check. The other rule would be judged at the group's threshold,
/// where alone its lint has none (clippy's `excessive_nesting` is off without `excessive-nesting-threshold`).
fn threshold_agrees(threshold: &Threshold, a: &Rule, b: &Rule) -> bool {
    match (a.params.get(threshold.name), b.params.get(threshold.name)) {
        (Some(x), Some(y)) => x == y,
        (Some(_), None) => !is_threshold_check(threshold, b),
        (None, Some(_)) => !is_threshold_check(threshold, a),
        (None, None) => true,
    }
}

/// True when the rule's check, read with every `-` as `_` as `threshold_of` reads it, is the threshold's check.
fn is_threshold_check(threshold: &Threshold, rule: &Rule) -> bool {
    rule.check.replace('-', "_") == threshold.check
}

/// True when cctao writes the rule's params into a temporary file for its run: the entry's thresholds reach it by
/// `Reach::File` and the rule names one of them. Each call makes a new path (`cctao-<name>-<pid>-<n>`), so two rules'
/// check commands never match as one shared run. A `Reach::Arg` threshold is the same argument for every rule and
/// still shares; a `Reach::Dir` threshold reaches the run through the environment, one folder for the shared run.
fn writes_temp_params(rule: &Rule) -> bool {
    match entry_of(rule.engine).params {
        Params::Thresholds { thresholds, reach: Reach::File { .. }, .. } => {
            thresholds.iter().any(|threshold| rule.params.contains_key(threshold.name))
        }
        _ => false,
    }
}
