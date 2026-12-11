//! `run_group`: the rules of one shared group run through one check run, each rule read as if it had run alone.

use crate::entry_of::entry_of;
use crate::flowed::{flowed, Flowed};
use crate::group_threshold::group_threshold;
use crate::host::Host;
use crate::pick_at::pick_at;
use crate::replayed_run::{replayed_run, Seen};
use crate::rule_run_of::rule_run_of;
use crate::run_pass::run_pass;
use crate::types::{EngineVersion, Hit, HitsFn, RuleRun, Stop};
use procio::{Cmd, ProcError};
use rules::{RelPath, Rule, RuleFile, Severity};
use std::cell::{Cell, RefCell};
use std::io;
use std::path::Path;

pub(crate) fn run_group(
    file: &RuleFile,
    rules: &[&Rule],
    folder: Result<&Path, &Stop>,
    only: &[RelPath],
    host: &Host,
    versions: &[EngineVersion],
    hits: &HitsFn,
) -> Vec<RuleRun> {
    let helpers: Seen = RefCell::new(Vec::new());
    let run_of = |at: usize, got: Result<Vec<Hit>, Stop>, raw_chars: Option<usize>| {
        (at, rule_run_of(file, rules[at], got, only, versions, raw_chars))
    };
    let mut done = Vec::new();
    let mut pending = Vec::new();
    for (at, rule) in rules.iter().enumerate() {
        match probed(rule, folder, host, &helpers, hits) {
            (_, true) => pending.push(at),
            (got, false) => done.push(run_of(at, got, None)),
        }
    }
    while !pending.is_empty() {
        let conf = group_threshold(rules, &pending, folder);
        let env = conf.as_ref().map_or(&[][..], |conf| conf.env.as_slice());
        let ran = run_pass(rules, &pending, folder, host, &helpers, hits, env);
        drop(conf);
        let unknown = |(got, chars): &Flowed| matches!(got, Err(Stop::UnknownCheck { .. })) && chars.is_some();
        let some_unknown = ran.iter().any(unknown);
        let chars = ran.iter().find_map(|(_, chars)| *chars);
        let (rest, settled): (Vec<_>, Vec<_>) =
            pending.into_iter().zip(ran).partition(|(_, flowed)| some_unknown && !unknown(flowed));
        let target = settled.iter().map(|(at, _)| *at).find(|at| rules[*at].severity != Severity::Watch);
        for (at, (got, _)) in settled {
            done.push(run_of(at, got, if Some(at) == target { chars } else { None }));
        }
        pending = rest.into_iter().map(|(at, _)| at).collect();
    }
    done.sort_by_key(|(at, _)| *at);
    done.into_iter().map(|(_, run)| run).collect()
}

/// The probe flow of `rule`, and whether it reached its check run, which answers as a run that could not start.
fn probed(
    rule: &Rule,
    folder: Result<&Path, &Stop>,
    host: &Host,
    helpers: &Seen,
    hits: &HitsFn,
) -> (Result<Vec<Hit>, Stop>, bool) {
    let entry = entry_of(rule.engine);
    let reached = Cell::new(false);
    let run = |cmd: &Cmd| match pick_at(entry, &rule.check, cmd) {
        Some(_) => {
            reached.set(true);
            Err(ProcError::Spawn { program: cmd.program.clone(), io: io::Error::other("the probe pass runs no check") })
        }
        None => replayed_run(helpers, cmd, cmd, host.run),
    };
    let (got, _) = flowed(rule, folder, host, &run, hits);
    (got, reached.get())
}
