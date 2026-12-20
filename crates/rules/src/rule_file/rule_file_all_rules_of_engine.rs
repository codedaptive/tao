use super::RuleFile;
use crate::{Engine, Rule};

impl RuleFile {
    pub fn all_rules_of_engine(&self, engine: Engine) -> Vec<&Rule> {
        self.rules
            .iter()
            .chain(&self.not_applicable_rules)
            .filter(|rule| rule.engine == engine)
            .collect()
    }
}
