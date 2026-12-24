use super::check_batched;
use crate::host::Host;
use crate::types::Stop;
use ports::{Cmd, Output};
use rules::Rule;

pub(crate) fn check_run(cmd: &Cmd, host: &Host, rule: &Rule) -> Result<Output, Stop> {
    Ok(check_batched(&[], &|_, _| cmd.clone(), host, rule, &|_, out| Ok(out.clone()))?.remove(0))
}
