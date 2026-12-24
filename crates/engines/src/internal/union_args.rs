use crate::entry::{Entry, Pick};
use rules::Engine;
use std::ffi::OsString;

pub(crate) fn union_args(entry: &Entry, checks: &[&str]) -> Vec<OsString> {
    let mut distinct: Vec<&str> = Vec::new();
    for check in checks {
        if !distinct.contains(check) {
            distinct.push(check);
        }
    }
    match entry.pick {
        Pick::Arg(flag) if entry.engine == Engine::Ruff => vec![OsString::from(format!("{flag}{}", distinct.join(",")))],
        pick => distinct.iter().filter_map(|check| Some(OsString::from(format!("{}{check}", pick.flag(check)?)))).collect(),
    }
}
