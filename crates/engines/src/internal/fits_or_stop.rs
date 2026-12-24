use super::process_stop::process_stop;
use super::too_long::too_long;
use crate::types::Stop;
use ports::Cmd;

pub(crate) fn fits_or_stop(cmd: &Cmd) -> Result<(), Stop> {
    too_long(cmd).map_or(Ok(()), |err| Err(process_stop(err)))
}
