use super::{rule_yaml_path, rule_yaml_why};
use ports::{FileError, Files};
use std::path::Path;

pub(crate) fn read_rule_yaml(files: &dyn Files, folder: &Path, check: &str) -> Result<String, String> {
    let path = rule_yaml_path(files, folder, check)?;
    let folder = files.resolve_dir(folder).map_err(|err| rule_yaml_why(err, check))?;
    let bytes = files.read_single_link(&folder, &path).map_err(|err| rule_yaml_why(err, check))?;
    String::from_utf8(bytes).map_err(|_| rule_yaml_why(FileError::NotText, check))
}
