//! `strip_verbatim_disk`: a verbatim disk path (`\\?\C:\...`) in the plain disk form `windows_path` gives.

use std::path::{Path, PathBuf};

/// `path` without its leading `\\?\` when its text starts `\\?\X:\` (X an ASCII letter); any other path (a bare
/// `\\?\X:`, no prefix, text that is not UTF-8) as given. A verbatim UNC path (`\\?\UNC\server\share\...`) is not
/// stripped: it is returned as given, still verbatim. Pure text work. Why: the canonical rule folder on Windows is
/// verbatim (`\\?\C:\...`) while engines print `C:\...`; `rel_to_folder` compares the two as `Path` prefixes, which a
/// Disk and a VerbatimDisk prefix never match, and `exclude_arg`, `detekt_args`, `repo_config` and the tests'
/// `link_folder` give the path to a program that takes the plain form. So a folder on a network share keeps its
/// verbatim form for them all: `rel_to_folder` places no path an engine prints in full as `\\server\share\...` under
/// it, a vulture `--exclude` built from it does not match those plain paths, and detekt, PHPStan and `mklink` are
/// given it verbatim.
pub(crate) fn strip_verbatim_disk(path: &Path) -> PathBuf {
    match path.to_str().and_then(|text| text.strip_prefix(r"\\?\")) {
        Some(rest) if matches!(rest.as_bytes(), [letter, b':', b'\\', ..] if letter.is_ascii_alphabetic()) => {
            rest.into()
        }
        _ => path.into(),
    }
}
