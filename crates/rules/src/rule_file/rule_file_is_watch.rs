use super::RuleFile;
use crate::Severity;

impl RuleFile {
    pub fn is_watch(&self, id: &str) -> bool {
        self.rule(id).is_some_and(|rule| rule.severity == Severity::Watch)
    }
}
