use super::{TempDir, TempFile};
use std::ffi::OsString;

pub(crate) struct ThresholdRun<'a> {
    pub args: Vec<OsString>,
    pub env: Vec<(OsString, OsString)>,
    pub(super) _file: Option<TempFile<'a>>,
    pub(super) _dir: Option<TempDir<'a>>,
}
