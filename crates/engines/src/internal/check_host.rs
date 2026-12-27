use crate::host::Host;
use crate::EnginePorts;
use ports::Cmd;
use std::cell::Cell;
use std::ffi::OsStr;

pub(crate) fn check_host<T>(ports: EnginePorts<'_>, base: Option<&str>, then: impl FnOnce(&Host) -> T) -> T {
    let run = |cmd: &Cmd| ports.processes.run(cmd, ports.env);
    let on_path = |program: &str| ports.processes.which(OsStr::new(program), ports.env).is_some();
    let host = Host {
        ports, run: &run, on_path: &on_path, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base, only: &[], settings: &[],
    };
    then(&host)
}
