use crate::joined_unless_rooted::joined_unless_rooted;
use crate::rule_folder::rule_folder;
use ports::Files;
use rules::RuleFile;
use std::path::{Path, PathBuf};

pub(crate) fn rule_folder_or_why(file: &RuleFile, repo: &Path, files: &dyn Files) -> Result<PathBuf, String> {
    rule_folder(file, repo, files).map_err(|err| {
        format!("cannot resolve the rule file's folder {}: {err}",
            joined_unless_rooted(repo, &file.folder.to_string_lossy()).display())
    })
}
