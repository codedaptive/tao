use crate::host::Host;
use crate::process_stop::process_stop;
use crate::types::Stop;
use ports::{Cmd, Output};

pub(crate) fn ran(cmd: &Cmd, host: &Host) -> Result<Output, Stop> {
    (host.run)(cmd).map_err(process_stop)
}
