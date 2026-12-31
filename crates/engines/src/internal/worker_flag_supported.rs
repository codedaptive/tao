use crate::host::Host;
use crate::resolved_program::resolved_program;
use ports::Cmd;
use rules::Engine;
use std::ffi::OsString;
use std::path::PathBuf;

pub(crate) fn worker_flag_supported(host: &Host, engine: Engine, base: &Cmd, flag: &str, probe: &[&str]) -> bool {
    let ports = host.ports;
    let program = resolved_program(PathBuf::from(&base.program), base.cwd.as_deref(), ports);
    let key = (engine, program.join("--help"));
    let probed = &ports.memo.probed;
    if let Some(known) = probed.lock().unwrap_or_else(|err| err.into_inner()).get(&key) {
        return known.is_some();
    }
    let args = probe.iter().map(OsString::from).collect();
    let cmd = Cmd { args, stdin: Default::default(), ..base.clone() };
    let found = (host.run)(&cmd).is_ok_and(|out| {
        out.code == Some(0)
            && [&out.stdout, &out.stderr].iter().any(|text| {
                String::from_utf8_lossy(text)
                    .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
                    .any(|token| token == flag)
            })
    });
    probed.lock().unwrap_or_else(|err| err.into_inner()).insert(key, found.then(String::new));
    found
}
