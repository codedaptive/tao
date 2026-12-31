use super::{command_line_units, path_batches};
use crate::counted_chars::counted_chars;
use crate::fits_or_stop::fits_or_stop;
use crate::host::Host;
use crate::process_stop::process_stop;
use crate::types::Stop;
use crate::with_paths::with_paths;
use crate::worker_launch::worker_launch;
use ports::{Cmd, Output};
use rules::Rule;
use std::ffi::OsString;

pub(crate) fn check_batched<T>(
    paths: &[OsString],
    build: &dyn Fn(usize, &[OsString]) -> Cmd,
    host: &Host,
    rule: &Rule,
    read: &dyn Fn(&[OsString], &Output) -> Result<T, Stop>,
) -> Result<Vec<T>, Stop> {
    let mut base = build(0, &[]);
    let fixed = base.args.len();
    let env_start = base.env.len();
    let launch = worker_launch(host, rule.engine, &mut base);
    let worker_args = base.args.len() != fixed;
    let mut batches = path_batches(command_line_units(&base.program, &base.args), paths);
    if paths.is_empty() {
        if worker_args {
            fits_or_stop(&base)?;
        }
        batches.push(0..0);
    }
    let mut results = Vec::with_capacity(batches.len());
    let mut sum = 0;
    for (index, range) in batches.into_iter().enumerate() {
        let batch = &paths[range];
        let cmd = if worker_args {
            with_paths(&base, batch)
        } else {
            let mut cmd = build(index, batch);
            cmd.env.extend_from_slice(&base.env[env_start..]);
            cmd
        };
        let out = launch(&cmd).map_err(process_stop)?;
        sum += counted_chars(rule, &cmd, &out, &[rule.check.as_str()]);
        match read(batch, &out) {
            Ok(result) => results.push(result),
            Err(stop) => {
                host.raw_chars.set(Some(sum));
                return Err(stop);
            }
        }
    }
    host.raw_chars.set(Some(sum));
    Ok(results)
}
