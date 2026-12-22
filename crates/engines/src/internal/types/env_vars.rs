use std::ffi::OsString;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EnvVars(pub Vec<(OsString, OsString)>);
