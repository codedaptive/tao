use super::RuleFile;
use crate::{Engine, Rule};

impl RuleFile {
    pub fn rules_of_engine(&self, engine: Engine) -> Vec<&Rule> {
        self.rules.iter().filter(|rule| rule.engine == engine).collect()
    }
}
