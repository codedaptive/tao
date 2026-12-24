use super::arg_units;
use std::ffi::{OsStr, OsString};

pub(crate) fn command_line_units(program: &OsStr, args: &[OsString]) -> usize {
    2 + program.to_string_lossy().encode_utf16().count()
        + args.iter().map(|arg| 1 + arg_units(arg)).sum::<usize>()
}
