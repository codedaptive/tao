//! `shared_cmd`: a rule's check run turned into the run it shares with the other rules of its group.

use crate::entry::{Entry, Pick};
use procio::Cmd;
use std::ffi::OsString;

pub(crate) fn shared_cmd(entry: &Entry, cmd: &Cmd, at: usize, union: &[OsString]) -> (Cmd, Cmd) {
    let mut key = cmd.clone();
    match entry.pick {
        Pick::Arg(_) => {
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

/// The flag of a ruff check run that adds its check to the project settings' selectors.
const EXTEND: &str = "--extend-select=";

/// `arg` with a leading `--select=` turned into `--extend-select=`; any other argument as it is.
fn extended(arg: &OsString) -> OsString {
    match arg.to_str().and_then(|text| text.strip_prefix("--select=")) {
        Some(codes) => format!("{EXTEND}{codes}").into(),
        None => arg.clone(),
    }
}
