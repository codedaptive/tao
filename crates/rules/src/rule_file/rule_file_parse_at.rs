use super::RuleFile;
use crate::Problem;
use std::path::Path;

impl RuleFile {
    pub fn parse_at(path: &Path, text: &str) -> Result<RuleFile, Vec<Problem>> {
        let folder = match path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent,
            _ => Path::new("."),
        };
        RuleFile::parse(text, folder)
    }
}
