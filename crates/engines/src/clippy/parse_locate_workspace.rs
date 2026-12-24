use crate::printed_start::printed_start;
use crate::types::ParseError;
use ports::Output;
use std::path::{Path, PathBuf};

pub fn parse_locate_workspace(out: &Output) -> Result<PathBuf, ParseError> {
    let fail = |what: &str| ParseError { why: format!("cargo locate-project: {what}: {:?}", printed_start(out)) };
    if out.code != Some(0) {
        return Err(fail("it did not exit 0"));
    }
    let printed = String::from_utf8_lossy(&out.stdout);
    let manifest = Path::new(printed.trim());
    let Some(root) = manifest
        .parent()
        .filter(|_| manifest.is_absolute() && manifest.file_name() == Some("Cargo.toml".as_ref()))
    else {
        return Err(fail("not an absolute path to a Cargo.toml"));
    };
    Ok(root.to_path_buf())
}
