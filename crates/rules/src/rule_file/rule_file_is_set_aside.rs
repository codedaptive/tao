use super::RuleFile;
use crate::Rule;

impl RuleFile {
    pub fn is_set_aside(&self, rule: &Rule) -> bool {
        self.not_applicable_rules.as_ptr_range().contains(&std::ptr::from_ref(rule))
    }
}
