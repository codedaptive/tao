use ports::PathEnv;
use std::ffi::OsStr;

pub(crate) fn pathext(env: &PathEnv) -> Option<&OsStr> {
    cfg!(windows).then(|| env.pathext.as_deref().unwrap_or_default())
}
