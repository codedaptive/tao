use super::RuleFile;
use crate::Kind;

impl RuleFile {
    pub fn cut_to_kind(&self, kind: Kind) -> RuleFile {
        let mut cut = self.clone();
        cut.rules.retain(|rule| rule.kind == kind);
        cut.not_applicable_rules.retain(|rule| rule.kind == kind);
        cut
    }
}
