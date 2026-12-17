use super::RuleFile;
use crate::Exception;

impl RuleFile {
    pub fn without_exceptions<'a>(&self, drop: impl IntoIterator<Item = &'a Exception>) -> RuleFile {
        let excluded: Vec<_> = drop.into_iter().collect();
        let mut file = self.clone();
        file.exceptions.retain(|exception| !excluded.contains(&exception));
        file
    }
}
