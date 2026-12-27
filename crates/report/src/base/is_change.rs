use rules::{Engine, Finding};

pub(super) fn is_change(finding: &Finding, change_rules: &[&str]) -> bool {
    finding.engine == Engine::Git || change_rules.contains(&finding.rule.as_str())
}
