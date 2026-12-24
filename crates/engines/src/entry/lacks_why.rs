use super::{Entry, Uses};
use rules::Rule;

pub(crate) fn lacks_why(entry: &Entry, rule: Option<&Rule>, version: Option<&str>) -> Option<String> {
    let version = version?;
    let installed = parts(version)?;
    let row = entry.since.iter().find(|row| {
        applies(entry, row.uses, rule) && parts(row.version).is_some_and(|oldest| installed < oldest)
    })?;
    Some(format!(
        "{name} {version} lacks {}, which cctao uses for this rule; install {name} {} or later",
        row.what, row.version, name = entry.name
    ))
}

fn applies(entry: &Entry, uses: Uses, rule: Option<&Rule>) -> bool {
    match uses {
        Uses::Every => true,
        Uses::Check(check) => rule.is_some_and(|rule| match (entry.rule_alias)(&rule.check) {
            Some(name) => name == check,
            None => rule.check == check,
        }),
        Uses::Param(param) => rule.is_some_and(|rule| rule.params.contains_key(param)),
        Uses::Config => rule.is_some_and(|rule| rule.config.is_some()),
    }
}

fn parts(version: &str) -> Option<Vec<u64>> {
    let mut numbers = Vec::new();
    for part in version.split('.') {
        if !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        numbers.push(part.parse().ok()?);
    }
    while numbers.last() == Some(&0) {
        numbers.pop();
    }
    Some(numbers)
}
