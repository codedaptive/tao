use super::{entry_cmd, narrow_cmd, param_args, param_why, threshold_run, Entry, Pick, Plain};
use crate::check_batched::check_batched;
use crate::failed::failed;
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::types::{Hit, Stop};
use ports::Output;
use rules::Rule;
use std::ffi::{OsStr, OsString};
use std::path::Path;

pub(crate) fn run_plain_with(
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
    plain: &Plain,
) -> Result<Vec<Hit>, Stop> {
    let mut args = param_args(entry, &rule.params).map_err(|err| failed(param_why(entry.name, err)))?;
    let threshold = threshold_run(entry, rule, folder, host.ports.files).map_err(failed)?;
    let pick = match entry.pick {
        Pick::Arg(_) | Pick::ArgBut { .. } | Pick::None => OsStr::new(&rule.check),
        Pick::File(_) => return Err(failed(format!("{} has no standard run for a check file", entry.name))),
    };
    let rule_config = match &threshold {
        Some(threshold) => {
            args.extend_from_slice(&threshold.args);
            None
        }
        None => rule.config.as_deref(),
    };
    let base = entry_cmd(entry, pick, &args, rule_config, folder, host.ports);
    let (mut cmd, narrowed) = narrow_cmd(entry, base, folder, host.only, host.ports.files);
    cmd.env.extend(threshold.iter().flat_map(|threshold| threshold.env.iter().cloned()));
    let read = |_: &[OsString], out: &Output| {
        if let Some(said) = (entry.unknown)(out, &rule.check) {
            return Err(Stop::UnknownCheck { said });
        }
        (entry.read)(out, &rule.check, folder, folder).map_err(|err| parse_failed(out, err))
    };
    let batches = check_batched(
        plain.paths.unwrap_or(&narrowed),
        &|i, batch| (plain.place)(i, &cmd, batch),
        host,
        rule,
        &read,
    )?;
    drop(threshold);
    Ok(batches.into_iter().flatten().collect())
}
