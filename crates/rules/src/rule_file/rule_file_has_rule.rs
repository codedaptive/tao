use super::RuleFile;

impl RuleFile {
    pub fn has_rule(&self, id: &str) -> bool {
        self.rule(id).is_some() || self.not_applicable_rules.iter().any(|rule| rule.id == id)
    }
}
