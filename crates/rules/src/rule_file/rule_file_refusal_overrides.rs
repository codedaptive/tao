use super::RuleFile;

impl RuleFile {
    pub fn refusal_overrides(&self) -> Vec<String> {
        self.refusal_overrides.iter().map(|s| s.name().to_string()).collect()
    }
}
