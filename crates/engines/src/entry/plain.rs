use ports::Cmd;
use std::ffi::OsString;

pub(crate) struct Plain<'a> {
    pub(crate) paths: Option<&'a [OsString]>,
    pub(crate) place: &'a dyn Fn(usize, &Cmd, &[OsString]) -> Cmd,
}
