use super::{command_line_units, path_batches};
use crate::counted_chars::counted_chars;
use crate::host::Host;
use crate::ran::ran;
use crate::types::Stop;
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
    let base = build(0, &[]);
    let mut batches = path_batches(command_line_units(&base.program, &base.args), paths);
    if paths.is_empty() {
        batches.push(0..0);
    }
    let mut results = Vec::with_capacity(batches.len());
    let mut sum = 0;
    for (index, range) in batches.into_iter().enumerate() {
        let batch = &paths[range];
        let cmd = build(index, batch);
        let out = ran(&cmd, host)?;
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
