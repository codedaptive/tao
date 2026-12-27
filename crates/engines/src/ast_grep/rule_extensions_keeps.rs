use super::RuleExtensions;
use std::path::Path;

impl RuleExtensions {
    pub(crate) fn keeps(&self, path: &Path) -> bool {
        let Some(extensions) = &self.0 else { return true };
        path.extension().and_then(|e| e.to_str()).is_some_and(|ext| extensions.contains(&ext))
    }
}
