use super::RuleFile;

impl RuleFile {
    pub fn refusal_overrides(&self) -> Vec<String> {
        let mut settings = self.refusal_overrides.clone();
        settings.sort();
        settings
    }
}
