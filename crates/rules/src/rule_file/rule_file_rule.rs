use super::RuleFile;
use crate::Rule;

impl RuleFile {
    pub fn rule(&self, id: &str) -> Option<&Rule> {
        self.rules.iter().find(|rule| rule.id == id)
    }
}
