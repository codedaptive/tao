use super::{RuleRun, Skipped};

impl RuleRun {
    pub fn with_skipped(self, skipped: Vec<Skipped>) -> Self {
        Self { skipped, ..self }
    }
}
