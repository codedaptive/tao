use crate::config_there::config_there;
use crate::held_reads::held_reads;
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::PathBuf;

const CONFIG_NAMES: [&str; 5] = [".vale", "_vale", "vale.ini", ".vale.ini", "_vale.ini"];

pub(crate) fn vale_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    if let Some(config) = &rule.config {
        return held_reads([crate::joined_unless_rooted::joined_unless_rooted(at.folder, config)], at.fs);
    }
    held_reads(at.folder.ancestors().find_map(|dir| {
        CONFIG_NAMES.iter().map(|name| dir.join(name)).find(|path| config_there(path, at.fs))
    }), at.fs)
}
