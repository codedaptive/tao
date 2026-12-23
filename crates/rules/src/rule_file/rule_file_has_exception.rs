use super::RuleFile;
use crate::Exception;

impl RuleFile {
    pub fn has_exception(&self, exception: &Exception) -> bool {
        self.exceptions.contains(exception)
    }
}
