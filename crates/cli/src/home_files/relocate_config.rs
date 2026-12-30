use super::relocation_error::CHECK_ACCESS;
use super::{config_path, legacy_config_path, relocation_error};
use crate::metadata_refusal::metadata_refusal;
use crate::UsageError;
use ccutillib::config_file::Error;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(crate) fn relocate_config(home: &Path) -> Result<(PathBuf, PathBuf), UsageError> {
    let source = legacy_config_path(home);
    let file = config_path(home);
    let target = file.path().to_path_buf();
    if entry(home, &target)?.is_some() {
        return Err(relocation_error(&source, &target, &Error::Conflict));
    }
    let Some(metadata) = entry(home, &source)? else {
        return Err(UsageError {
            what: format!("legacy config {} is missing", source.display()),
            fix: "Restore the legacy file if needed; otherwise there is nothing to move.".to_string(),
        });
    };
    require_plain(&source, &metadata, false)?;
    file.relocate_from(&source).map_err(|error| relocation_error(&source, &target, &error))?;
    Ok((source, target))
}

fn entry(home: &Path, path: &Path) -> Result<Option<fs::Metadata>, UsageError> {
    if let Some(parent) = path.parent().filter(|parent| *parent != home) {
        let Some(folder) = entry(home, parent)? else { return Ok(None) };
        require_plain(parent, &folder, true)?;
    }
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(UsageError {
            what: format!("cannot inspect {}: {error}", path.display()),
            fix: CHECK_ACCESS.to_string(),
        }),
    }
}

fn require_plain(path: &Path, metadata: &fs::Metadata, folder: bool) -> Result<(), UsageError> {
    if let Some(why) = metadata_refusal(metadata, folder) {
        return Err(UsageError {
            what: format!("{} {why}", path.display()),
            fix: "Use a regular legacy file and ordinary folders, without links or reparse points.".to_string(),
        });
    }
    Ok(())
}
