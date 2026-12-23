use std::ffi::OsString;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PathEnv {
    pub path: Option<OsString>,
    pub pathext: Option<OsString>,
}
