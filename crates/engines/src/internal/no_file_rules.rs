use crate::EnginePorts;
use crate::files_in_folder::files_in_folder;
use crate::no_file_rules_listed::no_file_rules_listed;
use crate::rule_folder::rule_folder;
use crate::shellcheck::shell_files;
use crate::types::NoFileRule;
use rules::RuleFile;
use std::path::Path;

pub fn no_file_rules(file: &RuleFile, repo: &Path, ports: EnginePorts<'_>) -> Vec<NoFileRule> {
    let folder = rule_folder(file, repo, ports.files).ok();
    let files = folder.as_deref().map_or(Ok(None), |dir| files_in_folder(dir, ports));
    no_file_rules_listed(file, folder.as_deref(), files.as_ref().map(|files| files.as_deref()), &|dir| shell_files(dir, ports), ports)
}
