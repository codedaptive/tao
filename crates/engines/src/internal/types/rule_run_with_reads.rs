use super::RuleRun;
use rules::RelPath;

impl RuleRun {
    pub fn with_reads(self, mut reads: Vec<RelPath>) -> Self {
        reads.sort();
        reads.dedup();
        Self { reads: Some(reads), ..self }
    }
}
