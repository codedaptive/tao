use crate::command_line_fits::command_line_fits;
use crate::counted_chars::counted_chars;
use crate::entry_of::entry_of;
use crate::flowed::{flowed, Flowed};
use crate::host::Host;
use crate::pick_at::pick_at;
use crate::replayed_run::{replayed_run, Seen};
use crate::shared_cmd::shared_cmd;
use crate::types::{HitsFn, Stop};
use crate::union_args::union_args;
use ports::{Cmd, ProcError};
use rules::{Rule, Severity};
use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::path::Path;
use std::sync::Mutex;

pub(crate) fn run_pass(
    rules: &[&Rule],
    pending: &[usize],
    folder: Result<&Path, &Stop>,
    host: &Host,
    helpers: &Seen,
    hits: &HitsFn<'_>,
    env: &[(OsString, OsString)],
    operands: Option<&[OsString]>,
) -> Vec<Flowed> {
    let checks: Vec<&str> = pending.iter().map(|at| rules[*at].check.as_str()).collect();
    let shared = Seen::default();
    let used_union = Cell::new(false);
    let mut batched = false;
    let mut first_keys = 0;
    let mut flows = Vec::with_capacity(pending.len());
    for &at in pending {
        let rule = rules[at];
        let entry = entry_of(rule.engine);
        let (flow, multiple) = run_member(rule, folder, host, hits, helpers, &shared, &|cmd| {
            let pick = pick_at(entry, &rule.check, cmd)?;
            Some(group_check(entry, cmd, pick, &checks, env, operands, &used_union))
        });
        flows.push(flow);
        batched |= multiple;
        if batched && used_union.get() {
            return run_pass(rules, pending, folder, host, helpers, hits, env, None);
        }
        if flows.len() == 1 {
            first_keys = shared.borrow().len();
        }
    }
    if first_keys > 0 && shared.borrow().len() == first_keys {
        share_count(rules, pending, &shared, &mut flows);
    }
    flows
}

fn run_member(
    rule: &Rule,
    folder: Result<&Path, &Stop>,
    host: &Host,
    hits: &HitsFn<'_>,
    helpers: &Seen,
    shared: &Seen,
    group: &dyn Fn(&Cmd) -> Option<(Cmd, Cmd)>,
) -> (Flowed, bool) {
    let reports = Mutex::default();
    let ports = crate::EnginePorts { worker_runs: host.ports.worker_runs.map(|_| &reports), ..host.ports };
    let picks = Cell::new(0usize);
    let launched = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        let Some((key, check)) = group(cmd) else {
            return replayed_run(helpers, cmd, cmd, host.run);
        };
        picks.set(picks.get() + 1);
        replayed_run(shared, &key, &check, &|actual| {
            let result = (host.run)(actual);
            if let (Some(local), Ok(_) | Err(ProcError::TimedOut { .. })) = (ports.worker_runs, &result) {
                launched.borrow_mut().push(local.lock().unwrap_or_else(|err| err.into_inner()).len());
            }
            result
        })
    };
    let flow = flowed(rule, folder, &Host { ports, ..*host }, &run, hits);
    if let Some(runs) = host.ports.worker_runs {
        let reports = reports.into_inner().unwrap_or_else(|err| err.into_inner());
        let actual = launched.into_inner().into_iter().filter_map(|at| reports.get(at).cloned());
        runs.lock().unwrap_or_else(|err| err.into_inner()).extend(actual);
    }
    (flow, picks.get() > 1)
}

fn group_check(
    entry: &crate::entry::Entry,
    cmd: &Cmd,
    pick: usize,
    checks: &[&str],
    env: &[(OsString, OsString)],
    operands: Option<&[OsString]>,
    used_union: &Cell<bool>,
) -> (Cmd, Cmd) {
    let mut cmd = cmd.clone();
    cmd.env.retain(|(name, _)| env.iter().all(|(set, _)| set != name));
    cmd.env.extend_from_slice(env);
    if let Some(paths) = operands {
        let mut replaced = cmd.clone();
        replaced.args.truncate(pick + 1);
        replaced.args.extend_from_slice(paths);
        if command_line_fits(&replaced) {
            used_union.set(true);
            cmd = replaced;
        }
    }
    let (key, union) = shared_cmd(entry, &cmd, pick, &union_args(entry, checks));
    if command_line_fits(&union) { (key, union) } else { (cmd.clone(), cmd) }
}

fn share_count(rules: &[&Rule], pending: &[usize], shared: &Seen, flows: &mut [Flowed]) {
    let non_watch_checks: Vec<&str> = pending
        .iter()
        .map(|at| rules[*at])
        .filter(|rule| rule.severity != Severity::Watch)
        .map(|rule| rule.check.as_str())
        .collect();
    if non_watch_checks.is_empty() {
        return;
    }
    let mut chars = 0;
    for (key, result) in shared.borrow().iter() {
        let Ok(out) = result else { return };
        chars += counted_chars(rules[pending[0]], key, out, &non_watch_checks);
    }
    for (_, count, _) in flows {
        if count.is_some() {
            *count = Some(chars);
        }
    }
}
