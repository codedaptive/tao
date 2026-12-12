//! `run_pass`: one run pass of a shared group (`run_group`), the check runs of its rules shared as one run.

use crate::entry_of::entry_of;
use crate::flowed::{flowed, Flowed};
use crate::host::Host;
use crate::pick_at::pick_at;
use crate::replayed_run::{replayed_run, Seen};
use crate::shared_cmd::shared_cmd;
use crate::types::{HitsFn, Stop};
use crate::union_args::union_args;
use procio::Cmd;
use rules::Rule;
use std::cell::RefCell;
use std::ffi::OsString;
use std::path::Path;

pub(crate) fn run_pass(
    rules: &[&Rule],
    pending: &[usize],
    folder: Result<&Path, &Stop>,
    host: &Host,
    helpers: &Seen,
    hits: &HitsFn,
    env: &[(OsString, OsString)],
    operands: Option<&[OsString]>,
) -> Vec<Flowed> {
    let checks: Vec<&str> = pending.iter().map(|at| rules[*at].check.as_str()).collect();
    let shared: Seen = RefCell::new(Vec::new());
    pending
        .iter()
        .map(|at| {
            let rule = rules[*at];
            let entry = entry_of(rule.engine);
            let run = |cmd: &Cmd| match pick_at(entry, &rule.check, cmd) {
                Some(pick) => {
                    let mut cmd = cmd.clone();
                    cmd.env.retain(|(name, _)| env.iter().all(|(set, _)| set != name));
                    cmd.env.extend_from_slice(env);
                    if let Some(operands) = operands {
                        cmd.args.truncate(pick + 1);
                        cmd.args.extend(operands.iter().cloned());
                    }
                    let (key, union) = shared_cmd(entry, &cmd, pick, &union_args(entry, &checks));
                    replayed_run(&shared, &key, &union, host.run)
                }
                None => replayed_run(helpers, cmd, cmd, host.run),
            };
            flowed(rule, folder, host, &run, hits)
        })
        .collect()
}
