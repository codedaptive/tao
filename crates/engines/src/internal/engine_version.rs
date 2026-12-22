use crate::entry::Entry;
use crate::host::Host;
use crate::program_for::program_for;
use crate::ran::ran;
use ports::Cmd;
use std::path::Path;

pub(crate) fn engine_version(entry: &Entry, folder: &Path, host: &Host) -> Option<String> {
    let probe = entry.version?;
    let cmd = Cmd {
        args: probe.args.iter().map(Into::into).collect(),
        cwd: Some(folder.to_path_buf()),
        ..Cmd::new(program_for(entry, Some(folder), host.ports))
    };
    let cmd = match probe.wrap {
        Some(wrap) => wrap(cmd),
        None => cmd,
    };
    ran(&cmd, host).ok().and_then(|out| (probe.read)(&out))
}
