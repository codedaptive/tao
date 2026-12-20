use super::RuleFile;

impl RuleFile {
    pub fn cut_to_ids(&self, ids: &[String]) -> (RuleFile, Vec<String>) {
        let mut cut = self.clone();
        cut.rules.retain(|rule| ids.contains(&rule.id));
        let mut unknown = Vec::new();
        for id in ids {
            if self.rule(id).is_none() && !unknown.contains(id) {
                unknown.push(id.clone());
            }
        }
        (cut, unknown)
    }
}
