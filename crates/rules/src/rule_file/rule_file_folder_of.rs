use super::RuleFile;
use std::path::Path;

impl RuleFile {
    pub fn folder_of(path: &Path) -> &Path {
        match path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent,
            _ => Path::new("."),
        }
    }
}
