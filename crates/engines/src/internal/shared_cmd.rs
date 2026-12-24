use crate::entry::{Entry, Pick};
use ports::Cmd;
use std::ffi::OsString;

pub(crate) fn shared_cmd(entry: &Entry, cmd: &Cmd, at: usize, union: &[OsString]) -> (Cmd, Cmd) {
    let mut key = cmd.clone();
    match entry.pick {
        Pick::Arg(_) | Pick::ArgBut { .. } => {
            let extend = key.args[at].to_str().is_some_and(|arg| arg.starts_with(EXTEND));
            key.args.splice(at..=at, union.iter().map(|arg| if extend { extended(arg) } else { arg.clone() }));
            (key.clone(), key)
        }
        Pick::File(_) | Pick::None => {
            if let Some(path) = key.args.get_mut(at) {
                *path = OsString::new();
            }
            (key, cmd.clone())
        }
    }
}

const EXTEND: &str = "--extend-select=";

fn extended(arg: &OsString) -> OsString {
    match arg.to_str().and_then(|text| text.strip_prefix("--select=")) {
        Some(codes) => format!("{EXTEND}{codes}").into(),
        None => arg.clone(),
    }
}
