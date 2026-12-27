use crate::entry_of::entry_of;
use crate::flowed::{flowed, Flowed};
use crate::group_threshold::group_threshold;
use crate::host::Host;
use crate::pick_at::pick_at;
use crate::replayed_run::{replayed_run, Seen};
use crate::rule_run_of::rule_run_of;
use crate::run_pass::run_pass;
use crate::types::{EngineVersion, Hit, HitsFn, RuleRun, Stop, Uncertain};
use crate::union_operands;
use ports::{Cmd, ProcError};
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
    hits: &HitsFn<'_>,
) -> Vec<RuleRun> {
    let helpers: Seen = RefCell::new(Vec::new());
    let run_of = |at: usize, got: Result<Vec<Hit>, Stop>, raw_chars: Option<usize>, uncertain: Vec<Uncertain>| {
        (at, rule_run_of(file, rules[at], got, only, versions, raw_chars).with_uncertain(uncertain))
    };
    let mut done = Vec::new();
    let mut pending = Vec::new();
    let mut runs = Vec::new();
    for (at, rule) in rules.iter().enumerate() {
        match probed(rule, folder, host, &helpers, hits) {
            (_, Some(run)) => {
                pending.push(at);
                runs.push(run);
            }
            (got, None) => done.push(run_of(at, got, None, Vec::new())),
        }
    }
    while !pending.is_empty() {
        let conf = group_threshold(rules, &pending, folder, host.ports.files);
        let env = conf.as_ref().map_or(&[][..], |conf| conf.env.as_slice());
        let operands = union_operands(entry_of(rules[pending[0]].engine), &runs);
        let ran = run_pass(rules, &pending, folder, host, &helpers, hits, env, operands.as_deref());
        drop(conf);
        let unknown = |(got, chars, _): &Flowed| matches!(got, Err(Stop::UnknownCheck { .. })) && chars.is_some();
        let some_unknown = ran.iter().any(unknown);
        let chars = ran.iter().find_map(|(_, chars, _)| *chars);
        let (rest, settled): (Vec<_>, Vec<_>) =
            pending.into_iter().zip(runs).zip(ran).partition(|(_, flowed)| some_unknown && !unknown(flowed));
        let target = settled.iter().map(|((at, _), _)| *at).find(|at| rules[*at].severity != Severity::Watch);
        for ((at, _), (got, _, uncertain)) in settled {
            done.push(run_of(at, got, if Some(at) == target { chars } else { None }, uncertain));
        }
        (pending, runs) = rest.into_iter().map(|(member, _)| member).unzip();
    }
    done.sort_by_key(|(at, _)| *at);
    done.into_iter().map(|(_, run)| run).collect()
}

fn probed(
    rule: &Rule,
    folder: Result<&Path, &Stop>,
    host: &Host,
    helpers: &Seen,
    hits: &HitsFn<'_>,
) -> (Result<Vec<Hit>, Stop>, Option<(Cmd, usize)>) {
    let entry = entry_of(rule.engine);
    let reached = Cell::new(None);
    let run = |cmd: &Cmd| match pick_at(entry, &rule.check, cmd) {
        Some(at) => {
            reached.set(Some((cmd.clone(), at)));
            Err(ProcError::Spawn { program: cmd.program.clone(), io: io::Error::other("the probe pass runs no check") })
        }
        None => replayed_run(helpers, cmd, cmd, host.run),
    };
    let (got, _, _) = flowed(rule, folder, host, &run, hits);
    (got, reached.into_inner())
}
