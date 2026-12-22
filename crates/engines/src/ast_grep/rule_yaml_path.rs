use super::rule_yaml_why;
use crate::outside::outside;
use ports::Files;
use std::path::{Path, PathBuf};

pub(crate) fn rule_yaml_path(files: &dyn Files, folder: &Path, check: &str) -> Result<PathBuf, String> {
    let path = files.resolve_file(&folder.join(check)).map_err(|err| rule_yaml_why(err, check))?;
    let resolved_folder = files.resolve_dir(folder).map_err(|err| rule_yaml_why(err, check))?;
    if !path.starts_with(&resolved_folder) {
        return Err(outside(check));
    }
    Ok(path)
}
