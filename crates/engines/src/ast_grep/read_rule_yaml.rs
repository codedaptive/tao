use super::{rule_yaml_path, rule_yaml_why};
use ports::{FileError, Files};
use rules::RuleSetting;
use std::path::Path;

pub(crate) fn read_rule_yaml(
    files: &dyn Files,
    folder: &Path,
    check: &str,
    settings: &[RuleSetting],
) -> Result<String, String> {
    let (dir, path) = rule_yaml_path(files, folder, check, settings)?;
    let bytes = if settings.contains(&RuleSetting::AstGrepRuleHardLinked) {
        files.read_still_linked(&dir, &path)
    } else {
        files.read_single_link(&dir, &path)
    }
    .map_err(|err| rule_yaml_why(err, check))?;
    String::from_utf8(bytes).map_err(|_| rule_yaml_why(FileError::NotText, check))
}
