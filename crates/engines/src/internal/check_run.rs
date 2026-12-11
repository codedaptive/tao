use crate::counted_chars::counted_chars;
use crate::host::Host;
use crate::ran::ran;
use crate::types::Stop;
use procio::{Cmd, Output};
use rules::Rule;

pub(crate) fn check_run(cmd: &Cmd, host: &Host, rule: &Rule) -> Result<Output, Stop> {
    let out = ran(cmd, host)?;
    host.raw_chars.set(Some(counted_chars(rule.engine, &out, &[rule.check.as_str()])));
    Ok(out)
}
