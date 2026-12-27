use super::{RuleRun, Uncertain};

impl RuleRun {
    pub fn with_uncertain(self, uncertain: Vec<Uncertain>) -> Self {
        Self { uncertain, ..self }
    }
}
