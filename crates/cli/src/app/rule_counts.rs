//! `rule_counts`: the rules' runs as the counts cctao check's savings estimate reads: each run, or once per session.

use crate::output::serde_name;
use crate::RuleCount;
use engines::RuleRun;
use rules::{RuleFile, Severity};
use std::collections::HashSet;

/// One count per run, in order: the rule's id, its engine's serde name (`ruff`, `ast-grep`), the characters its
/// counted run printed (0 when there was none) and whether there was one; with the keys of the runs counted here that
/// have one, in row order, for the session store. A run of a watch rule in `rf` has no count and no key: cctao prints
/// none of its findings, so nobody would have read its raw output, and it is in neither the engine runs nor the
/// baseline characters. A rule run alone carries its own run's characters, so a lone watch rule's run is left out
/// here. Engines put a shared run's characters on the first rule it settled that is not a watch rule, so it is
/// counted once, there; a shared run that settled only watch rules is counted on none. A run whose id names no rule in
/// `rf` is counted. With `recording` off nothing is counted: every row has chars 0 and not ran, `key` is not called
/// and there are no keys. With recording on and no session (`seen` is `None`) every run with characters counts, `key`
/// is not called and there are no keys. In a session, `key` is called once for each run with characters: a run whose
/// key is in `seen`, the keys the session counted before, or was counted earlier in `runs`, is a repeat, with chars 0
/// and not ran; a run with a new key is counted and its key returned; a run with no key (`None`: its files are not
/// known or cannot be read) is counted and returns no key.
pub(crate) fn rule_counts(
    runs: &[RuleRun],
    rf: &RuleFile,
    recording: bool,
    seen: Option<&HashSet<String>>,
    key: &dyn Fn(&RuleRun) -> Option<String>,
) -> (Vec<RuleCount>, Vec<String>) {
    let mut keys = Vec::new();
    let counts = runs
        .iter()
        .filter(|run| !rf.rules.iter().any(|rule| rule.id == run.rule && rule.severity == Severity::Watch))
        .map(|run| {
            let chars = match seen {
                _ if !recording => None,
                None => run.raw_chars,
                Some(seen) => counted(run, seen, &mut keys, key),
            };
            RuleCount {
                rule: run.rule.clone(),
                engine: serde_name(serde_json::to_value(run.engine)),
                chars: chars.map_or(0, |chars| u64::try_from(chars).unwrap_or(u64::MAX)),
                ran: chars.is_some(),
            }
        })
        .collect();
    (counts, keys)
}

/// The characters `run` counts in the session, `None` when it has none or is a repeat; a new key goes on `keys`.
fn counted(
    run: &RuleRun,
    seen: &HashSet<String>,
    keys: &mut Vec<String>,
    key: &dyn Fn(&RuleRun) -> Option<String>,
) -> Option<usize> {
    let chars = run.raw_chars?;
    match key(run) {
        Some(k) if seen.contains(&k) || keys.contains(&k) => None,
        Some(k) => {
            keys.push(k);
            Some(chars)
        }
        None => Some(chars),
    }
}
