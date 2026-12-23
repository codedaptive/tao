//! `detekt_args`: the arguments that give detekt its files, its config layers and the SARIF report's path.

use crate::operand::operand;
use program_path::strip_verbatim_disk;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The longest `--input` value made. Linux takes at most 128 KiB in one argument (MAX_ARG_STRLEN); this keeps well
/// under it, the same bound vulture's `--exclude` argument keeps (`exclude_arg`).
const MAX_ARG_BYTES: usize = 98304;

pub(crate) fn detekt_args(files: &[PathBuf], config: Option<&Path>, layer: &Path, report: &Path) -> Result<Vec<OsString>, String> {
    let input = joined(files.iter().map(PathBuf::as_path), operand)?;
    if input.as_encoded_bytes().len() > MAX_ARG_BYTES {
        return Err(format!(
            "too many Kotlin files for detekt's --input (more than {MAX_ARG_BYTES} bytes in one argument); narrowing the \
             rule's paths keeps the list short"
        ));
    }
    let layers: Vec<PathBuf> = config.into_iter().chain([layer]).map(strip_verbatim_disk).collect();
    let configs = joined(layers.iter().map(PathBuf::as_path), |path| path.as_os_str().to_owned())?;
    let mut sarif = OsString::from("sarif:");
    sarif.push(strip_verbatim_disk(report));
    Ok(vec!["--input".into(), input, "--config".into(), configs, "--report".into(), sarif])
}

/// Each path's bytes in the form `form` gives, joined by `,`; Err naming the first path that holds `,` or `;`.
fn joined<'a>(paths: impl Iterator<Item = &'a Path>, form: impl Fn(&Path) -> OsString) -> Result<OsString, String> {
    let mut value = OsString::new();
    for (index, path) in paths.enumerate() {
        if path.as_os_str().as_encoded_bytes().iter().any(|byte| matches!(byte, b',' | b';')) {
            return Err(format!("cannot give detekt the path {}: detekt splits its paths on `,` and `;`", path.display()));
        }
        if index > 0 {
            value.push(",");
        }
        value.push(form(path));
    }
    Ok(value)
}
