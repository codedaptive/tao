use super::RuleFile;
use crate::Engine;

impl RuleFile {
    pub fn engines(&self) -> Vec<Engine> {
        let mut engines = Vec::new();
        for rule in &self.rules {
            if !engines.contains(&rule.engine) {
                engines.push(rule.engine);
            }
        }
        engines
    }
}
