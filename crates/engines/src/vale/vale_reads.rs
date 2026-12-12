use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::PathBuf;

const CONFIG_NAMES: [&str; 5] = [".vale", "_vale", "vale.ini", ".vale.ini", "_vale.ini"];

pub(crate) fn vale_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    if let Some(config) = &rule.config {
        return Some(at.folder.join(config)).filter(|path| (at.read)(path).is_some()).into_iter().collect();
    }
    at.folder
        .ancestors()
        .find_map(|dir| CONFIG_NAMES.iter().map(|name| dir.join(name)).find(|path| (at.read)(path).is_some()))
        .into_iter()
        .collect()
}
