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
use ports::Cmd;
use rules::{Rule, Severity};
use std::cell::Cell;
use std::ffi::OsString;
use std::path::Path;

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
        let picks = Cell::new(0);
        let run = |cmd: &Cmd| {
            let Some(pick) = pick_at(entry, &rule.check, cmd) else {
                return replayed_run(helpers, cmd, cmd, host.run);
            };
            picks.set(picks.get() + 1);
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
            let (key, union) = shared_cmd(entry, &cmd, pick, &union_args(entry, &checks));
            if command_line_fits(&union) {
                replayed_run(&shared, &key, &union, host.run)
            } else {
                replayed_run(&shared, &cmd, &cmd, host.run)
            }
        };
        flows.push(flowed(rule, folder, host, &run, hits));
        batched |= picks.get() > 1;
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
