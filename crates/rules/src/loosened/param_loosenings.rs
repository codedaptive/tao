//! `param_loosenings`: how a change loosened, or may have loosened, one rule's `params`.

use super::LooseningKind::{self, AllowAdded, ParamsChanged, ThresholdRaised};
use super::rule_loosening::rule_loosening;
use super::Loosening;
use crate::{Engine, Rule};
use std::collections::BTreeSet;
use toml::Value;

/// One ranked loosening: its kind, `before` and `after`.
type Ranked = (LooseningKind, Option<String>, Option<String>);

/// The params whose higher value lets more through.
const THRESHOLDS: [&str; 5] = ["max_complexity", "max_lines", "max_nesting", "max_ratio", "floor"];

/// Compares the `params` of one rule at the base and now, key by key in name order, and pushes onto `found`:
/// - a threshold both sides give as a number (integer or float, compared as f64): ThresholdRaised when now's is
///   higher, nothing when it is lower or equal;
/// - `allow` on a rule whose engine is now clippy, each side an array of strings or absent: an AllowAdded per lint
///   in now's list the base's lacks, in now's order; a lint removed gives nothing;
/// - any other difference in a key (added, removed, another value, or a threshold or clippy `allow` not of the form
///   above): ParamsChanged.
///
/// ThresholdRaised and ParamsChanged hold in `before` and `after` the key with its value as TOML writes it inline
/// (`max_lines = 100`, `style = "strict"`), None on the side where the key is absent: the key goes with the value so
/// a reader can tell which param it was.
pub(super) fn param_loosenings(base: &Rule, now: &Rule, found: &mut Vec<Loosening>) {
    let keys: BTreeSet<&String> = base.params.keys().chain(now.params.keys()).collect();
    for key in keys {
        let (before, after) = (base.params.get(key), now.params.get(key));
        if before == after {
            continue;
        }
        match ranked(key, before, after, now.engine == Engine::Clippy) {
            Some(list) => found.extend(list.into_iter().map(|(kind, before, after)| rule_loosening(kind, base, before, after))),
            None => found.push(rule_loosening(ParamsChanged, base, written(key, before), written(key, after))),
        }
    }
}

/// The loosenings of a key whose two differing values can be ranked: a threshold numeric on both sides, or `allow`
/// of a clippy rule as lint lists on both sides; empty when that change tightens. None when the key cannot be ranked.
fn ranked(key: &str, before: Option<&Value>, after: Option<&Value>, clippy: bool) -> Option<Vec<Ranked>> {
    if THRESHOLDS.contains(&key) {
        let raised = number(after)? > number(before)?;
        return Some(if raised { vec![(ThresholdRaised, written(key, before), written(key, after))] } else { vec![] });
    }
    if key == "allow" && clippy {
        let (earlier, later) = (lints(before)?, lints(after)?);
        let added = later.into_iter().filter(|lint| !earlier.contains(lint));
        return Some(added.map(|lint| (AllowAdded, None, Some(lint.to_string()))).collect());
    }
    None
}

/// The value as a number when it is a TOML integer or float.
fn number(value: Option<&Value>) -> Option<f64> {
    match value? {
        Value::Integer(n) => Some(*n as f64),
        Value::Float(n) => Some(*n),
        _ => None,
    }
}

/// The lints of an `allow`: empty when absent, None when it is not an array of strings.
fn lints(value: Option<&Value>) -> Option<Vec<&str>> {
    match value {
        None => Some(Vec::new()),
        Some(Value::Array(items)) => items.iter().map(Value::as_str).collect(),
        Some(_) => None,
    }
}

/// `<key> = <value>` as TOML writes the value inline; None when the key is absent.
fn written(key: &str, value: Option<&Value>) -> Option<String> {
    value.map(|value| format!("{key} = {value}"))
}
