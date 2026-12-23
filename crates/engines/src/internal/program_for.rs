use crate::entry::Entry;
use rules::Engine;
use std::ffi::{OsStr, OsString};
use std::path::Path;

pub(crate) fn program_for(entry: &Entry, folder: Option<&Path>, ports: crate::EnginePorts<'_>) -> OsString {
    match (entry.engine, folder) {
        (Engine::Eslint, Some(folder)) => {
            ports.processes.which_in_dir(&folder.join("node_modules").join(".bin"), OsStr::new("eslint"), ports.env)
                .map_or_else(|| OsString::from(entry.program), |local| local.into_os_string())
        }
        _ => OsString::from(entry.program),
    }
}
