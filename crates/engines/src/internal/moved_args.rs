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
///
/// The MSVC slash forms of these (`/I`, `/external:I`, `/FI`, `/Fo`, `/Fe`) are in `SLASH_FLAGS`, read only when the
/// caller's `windows` is true (`cfg!(windows)` at `write_compile_database`).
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

/// The MSVC (clang-cl) path flags, read only on the caller's `windows` gate, each with whether its value may also be
/// the next argument (all take it attached), as `clang-cl /?` (clang 23.1.6) lists them: `/I <dir>`,
/// `/external:I <dir>` and `/FI <value>` take either; `/Fo<file or dir/>` and `/Fe<file or dir/>` attached only, so a
/// bare `/Fo` leaves the next argument to the other rules. Off the gate a unix path such as `/Fonts/a.c` is a path,
/// never `/Fo` with a value. Matched case-sensitively, as clang-cl's table is.
const SLASH_FLAGS: &[(&str, bool, bool)] =
    &[("/I", true, true), ("/external:I", true, true), ("/FI", true, true), ("/Fo", true, false), ("/Fe", true, false)];

/// `args` with each path under a `heads` form taken through `moved_path`, relative paths from `folder`: the value of
/// a flag in `PATH_FLAGS`, or in `SLASH_FLAGS` (`/I`, `/external:I`, `/FI`, `/Fo`, `/Fe`) only when `windows` (the
/// caller's gate: `cfg!(windows)` at `write_compile_database`) is true (attached, the longest matching flag first so
/// `-include-pch` is not read as `-include`; or the next argument after a flag alone that takes one, which `/Fo` and
/// `/Fe` never do: their value is attached only), an absolute argument, and a relative argument equal to `source` (the entry's file
/// as given). Every other argument, and a path `moved_path` leaves alone, is kept exactly.
pub(crate) fn moved_args(
    args: &[String],
    folder: &Path,
    heads: &[PathBuf],
    copy_top: &Path,
    source: Option<&str>,
    windows: bool,
) -> Vec<String> {
    let moved = |path: &str| moved_path(path, folder, heads, copy_top).map(|to| to.to_string_lossy().into_owned());
    let flags = || {
        let slash = SLASH_FLAGS.iter().copied().filter(|_| windows);
        PATH_FLAGS.iter().map(|&(flag, attaches)| (flag, attaches, true)).chain(slash)
    };
    let mut value_next = false;
    let mut out = Vec::with_capacity(args.len());
    for arg in args {
        let rewritten = if std::mem::take(&mut value_next) {
            moved(arg)
        } else if flags().any(|(flag, _, next)| next && flag.strip_suffix('=').unwrap_or(flag) == arg) {
            value_next = true;
            None
        } else if let Some((flag, value)) = attached(arg, flags()) {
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

/// The longest of `flags` (flag, attaches, takes the next argument) that may take an attached value and that `arg`
/// starts with, and the value after it; None when no such flag has a value attached.
fn attached<'a>(
    arg: &'a str,
    flags: impl Iterator<Item = (&'static str, bool, bool)>,
) -> Option<(&'static str, &'a str)> {
    flags
        .filter(|(_, attaches, _)| *attaches)
        .filter_map(|(flag, _, _)| arg.strip_prefix(flag).filter(|value| !value.is_empty()).map(|value| (flag, value)))
        .max_by_key(|(flag, _)| flag.len())
}
