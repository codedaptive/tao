use super::picked_rules;
use crate::sarif::sarif_unanswered;

pub(crate) fn detekt_unanswered(stdout: &str, checks: &[&str]) -> usize {
    let ids: Vec<String> = checks
        .iter()
        .flat_map(|check| picked_rules(check))
        .map(|(set, rule)| format!("detekt.{set}.{rule}"))
        .collect();
    sarif_unanswered(stdout, &[&ids.join(",")])
}
