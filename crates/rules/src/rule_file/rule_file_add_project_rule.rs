use super::RuleFile;
use crate::Rule;

impl RuleFile {
    pub fn add_project_rule(&mut self, rule: Option<Rule>) {
        self.rules.extend(rule);
    }
}
