use super::RuleFile;
use crate::Engine;

impl RuleFile {
    pub fn has_engine(&self, engine: Engine) -> bool {
        self.rules.iter().any(|rule| rule.engine == engine)
    }
}
