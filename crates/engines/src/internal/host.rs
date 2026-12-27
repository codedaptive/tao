use crate::{EnginePorts, Skipped, Uncertain};
use ports::{Cmd, Output, ProcError};
use rules::RelPath;
use std::cell::Cell;

pub(crate) struct Host<'a> {
    pub(crate) ports: EnginePorts<'a>,
    pub(crate) run: &'a dyn Fn(&Cmd) -> Result<Output, ProcError>,
    pub(crate) on_path: &'a dyn Fn(&str) -> bool,
    pub(crate) raw_chars: &'a Cell<Option<usize>>,
    pub(crate) skipped: &'a Cell<Vec<Skipped>>,
    pub(crate) uncertain: &'a Cell<Vec<Uncertain>>,
    pub(crate) base: Option<&'a str>,
    pub(crate) only: &'a [RelPath],
    pub(crate) settings: &'a [rules::RuleSetting],
}
