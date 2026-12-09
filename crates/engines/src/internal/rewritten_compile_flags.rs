//! `rewritten_compile_flags`: a `compile_flags.txt` with its paths under the head's top named under the copy's.

use crate::moved_args::moved_args;
use std::path::{Path, PathBuf};

/// `bytes`, a `compile_flags.txt` (one flag per line) in the head folder `folder`, with each line taken as one
/// argument through `moved_args`, relative paths from `folder` (clang takes them from the folder holding the file).
/// Written back one per line with each line's ending (`\n` or `\r\n`) and the final newline, or its absence, as
/// given. `windows` reads MSVC slash flags (`/I`, `/Fo`, ...) as path flags, as `moved_args` says. Err when `bytes`
/// is not UTF-8.
pub(crate) fn rewritten_compile_flags(
    bytes: &[u8],
    folder: &Path,
    heads: &[PathBuf],
    copy_top: &Path,
    windows: bool,
) -> Result<Vec<u8>, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "not UTF-8 text".to_string())?;
    let lines: Vec<(&str, bool)> =
        text.split('\n').map(|line| line.strip_suffix('\r').map_or((line, false), |value| (value, true))).collect();
    let args: Vec<String> = lines.iter().map(|(value, _)| value.to_string()).collect();
    let moved = moved_args(&args, folder, heads, copy_top, None, windows);
    let written: Vec<String> =
        moved.into_iter().zip(&lines).map(|(arg, (_, cr))| if *cr { arg + "\r" } else { arg }).collect();
    Ok(written.join("\n").into_bytes())
}
