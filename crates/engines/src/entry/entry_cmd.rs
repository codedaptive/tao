use super::{Entry, Pick};
use crate::program_for::program_for;
use ports::Cmd;
use std::ffi::{OsStr, OsString};
use std::path::Path;

pub(crate) fn entry_cmd(entry: &Entry, pick: &OsStr, params: &[OsString], config: Option<&str>, cwd: &Path, ports: crate::EnginePorts<'_>) -> Cmd {
    let mut args: Vec<OsString> = entry.args.iter().map(OsString::from).collect();
    match entry.pick {
        Pick::Arg(_) | Pick::ArgBut { .. } => {
            args.extend(entry.pick.flag(&pick.to_string_lossy()).map(|flag| joined(flag, pick)));
        }
        Pick::File(option) => args.extend([OsString::from(option), pick.to_os_string()]),
        Pick::None => {}
    }
    args.extend_from_slice(params);
    if let (Some(option), Some(config)) = (entry.config, config) {
        args.push(joined(option, OsStr::new(config)));
    }
    args.extend(entry.after.iter().map(OsString::from));
    Cmd { args, cwd: Some(cwd.to_path_buf()), ..Cmd::new(program_for(entry, Some(cwd), ports)) }
}

fn joined(flag: &str, value: &OsStr) -> OsString {
    let mut arg = OsString::from(flag);
    arg.push(value);
    arg
}
