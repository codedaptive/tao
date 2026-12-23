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
use std::cell::RefCell;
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
    let shared: Seen = RefCell::new(Vec::new());
    let mut flows: Vec<Flowed> = pending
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
        .collect();
    let non_watch_checks: Vec<&str> = pending
        .iter()
        .map(|at| rules[*at])
        .filter(|rule| rule.severity != Severity::Watch)
        .map(|rule| rule.check.as_str())
        .collect();
    if non_watch_checks.is_empty() {
        return flows;
    }
    if let [(key, Ok(out))] = shared.borrow().as_slice() {
        let chars = counted_chars(rules[pending[0]], key, out, &non_watch_checks);
        for (_, count) in &mut flows {
            if count.is_some() {
                *count = Some(chars);
            }
        }
    }
    flows
}
