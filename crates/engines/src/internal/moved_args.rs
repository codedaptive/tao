//! `moved_args`: a compiler's arguments with each path under the head's top named under the copy's top.

use crate::moved_path::moved_path;
use std::path::{Path, PathBuf};

/// The compiler flags whose value is a path, and whether the value may be attached to the flag (`-I../inc`,
/// `--sysroot=/sdk`) as well as given as the next argument (`-I ../inc`). A flag ending in `=` stands alone without
/// its `=`. Each kind is here because its path is read by the compile:
/// - header and include search paths: `-I`, `-isystem`, `-iquote`, `-idirafter`, `-iframework`, `-F`;
/// - files read before the source: `-include`, `-include-pch`, `-imacros`, `-ivfsoverlay` (next argument only, as
///   clang-tidy's own databases write it), `-fmodule-map-file=`;
/// - the system root and the toolchain the headers come from: `-isysroot`, `--sysroot=`, `-resource-dir=`,
///   `--gcc-toolchain=`, `-B`;
/// - files the compile reads or writes beside the source: `-L`, `-o`, `-MF`, `-fmodules-cache-path=`,
///   `-fprofile-use=`, `-fprofile-instr-use=`.
const PATH_FLAGS: &[(&str, bool)] = &[
    ("-I", true),
    ("-isystem", true),
    ("-iquote", true),
    ("-idirafter", true),
    ("-iframework", true),
    ("-F", true),
    ("-include", true),
    ("-include-pch", true),
    ("-imacros", true),
    ("-ivfsoverlay", false),
    ("-fmodule-map-file=", true),
    ("-isysroot", true),
    ("--sysroot=", true),
    ("-resource-dir=", true),
    ("--gcc-toolchain=", true),
    ("-B", true),
    ("-L", true),
    ("-o", true),
    ("-MF", true),
    ("-fmodules-cache-path=", true),
    ("-fprofile-use=", true),
    ("-fprofile-instr-use=", true),
];

/// `args` with each path under a `heads` form taken through `moved_path`, relative paths from `folder`: the value of
/// a flag in `PATH_FLAGS` (attached, the longest matching flag first so `-include-pch` is not read as `-include`, or
/// the next argument after the flag alone), an absolute argument, and a relative argument equal to `source` (the
/// entry's file as given). Every other argument, and a path `moved_path` leaves alone, is kept exactly.
pub(crate) fn moved_args(
    args: &[String],
    folder: &Path,
    heads: &[PathBuf],
    copy_top: &Path,
    source: Option<&str>,
) -> Vec<String> {
    let moved = |path: &str| moved_path(path, folder, heads, copy_top).map(|to| to.to_string_lossy().into_owned());
    let mut value_next = false;
    let mut out = Vec::with_capacity(args.len());
    for arg in args {
        let rewritten = if std::mem::take(&mut value_next) {
            moved(arg)
        } else if PATH_FLAGS.iter().any(|(flag, _)| flag.strip_suffix('=').unwrap_or(flag) == arg) {
            value_next = true;
            None
        } else if let Some((flag, value)) = attached(arg) {
            moved(value).map(|to| format!("{flag}{to}"))
        } else if Path::new(arg).is_absolute() || source == Some(arg.as_str()) {
            moved(arg)
        } else {
            None
        };
        out.push(rewritten.unwrap_or_else(|| arg.clone()));
    }
    out
}

/// The longest flag in `PATH_FLAGS` that may take an attached value and that `arg` starts with, and the value after
/// it; None when no such flag has a value attached.
fn attached(arg: &str) -> Option<(&'static str, &str)> {
    PATH_FLAGS
        .iter()
        .filter(|(_, attaches)| *attaches)
        .filter_map(|(flag, _)| arg.strip_prefix(flag).filter(|value| !value.is_empty()).map(|value| (*flag, value)))
        .max_by_key(|(flag, _)| flag.len())
}
