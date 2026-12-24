use super::rule_yaml_why;
use crate::outside::outside;
use ports::{FileError, FileKind, Files};
use std::path::{Component, Path, PathBuf};

pub(crate) fn rule_yaml_path(files: &dyn Files, folder: &Path, check: &str) -> Result<PathBuf, String> {
    let mut path = files.resolve_dir(folder).map_err(|err| rule_yaml_why(err, check))?;
    if program_path::folder_marked(Path::new(check)) {
        return Err(rule_yaml_why(FileError::NotAFolder, check));
    }
    for part in program_path::folded(Path::new(check)).components() {
        let Component::Normal(name) = part else {
            return Err(outside(check));
        };
        path.push(name);
        match files.read_link_info(&path) {
            Ok(info) if info.kind == FileKind::Link => {
                return Err(format!("ast-grep rule {check} meets a link: cctao opens a rule YAML without following links"));
            }
            Ok(_) => {}
            Err(err) => return Err(rule_yaml_why(err, check)),
        }
    }
    Ok(path)
}
