use super::picked_rules;
use crate::sarif::sarif_answered;

pub(crate) fn detekt_answered(stdout: &str, checks: &[&str]) -> usize {
    let ids: Vec<String> = checks
        .iter()
        .flat_map(|check| picked_rules(check))
        .map(|(set, rule)| format!("detekt.{set}.{rule}"))
        .collect();
    sarif_answered(stdout, &ids.iter().map(String::as_str).collect::<Vec<_>>())
}
