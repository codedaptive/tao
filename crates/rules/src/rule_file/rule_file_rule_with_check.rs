use super::RuleFile;
use crate::{Engine, Rule};

impl RuleFile {
    pub fn rule_with_check(&self, engine: Engine, check: &str) -> Option<&Rule> {
        self.rules.iter().find(|rule| rule.engine == engine && rule.check == check)
    }
}
