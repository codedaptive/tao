use crate::reads_at::ReadsAt;
use crate::regular_text::regular_text;
use rules::Rule;
use std::path::PathBuf;

const CONFIG_NAMES: [&str; 5] = [".vale", "_vale", "vale.ini", ".vale.ini", "_vale.ini"];

pub(crate) fn vale_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    if let Some(config) = &rule.config {
        return Some(at.folder.join(config)).filter(|path| regular_text(path, at.fs).is_some()).into_iter().collect();
    }
    at.folder
        .ancestors()
        .find_map(|dir| CONFIG_NAMES.iter().map(|name| dir.join(name)).find(|path| regular_text(path, at.fs).is_some()))
        .into_iter()
        .collect()
}
