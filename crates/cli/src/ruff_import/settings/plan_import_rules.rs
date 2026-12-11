//! `plan_import_rules`: the rules an import of the project's ruff settings adds, and what existing rules gain.

use std::collections::BTreeMap;

use rules::{Engine, RuleFile};

use super::import_rules::ImportRules;
use super::new_ruff_rule::NewRuffRule;
use super::rule_gain::RuleGain;
use super::ruff_settings_parts::RuffSettingsParts;

/// One rule per selector of `parts`, in order (SPEC-engine-settings, 2, Into the rule file), each holding the
/// silencer entries its selector covers, and `config` when given. A ruff rule of `existing` whose check is the
/// selector gains those entries instead, and `config` when it is an own rule (not `tm-`) with no `config` of its
/// own; it is listed only when it gains entries or `config`. Otherwise a new rule `ruff-<selector in lower case>`.
/// Err when a new rule's id is already one of `existing`'s rules, applicable or not.
pub(crate) fn plan_import_rules(
    parts: &RuffSettingsParts,
    existing: &RuleFile,
    config: Option<&str>,
) -> Result<ImportRules, String> {
    let mut out = ImportRules::default();
    for selector in &parts.selectors {
        let ignore: Vec<String> = parts.ignore.iter().filter(|code| covers(selector, code)).cloned().collect();
        let per_file_ignores: BTreeMap<String, Vec<String>> = parts
            .per_file_ignores
            .iter()
            .map(|(glob, codes)| (glob.clone(), codes.iter().filter(|code| covers(selector, code)).cloned().collect()))
            .filter(|(_, codes): &(String, Vec<String>)| !codes.is_empty())
            .collect();
        let same_check = existing.rules.iter().find(|rule| rule.engine == Engine::Ruff && rule.check == *selector);
        if let Some(rule) = same_check {
            let from_set = rule.id.starts_with("tm-");
            let config = config.filter(|_| !from_set && rule.config.is_none()).map(str::to_string);
            if !ignore.is_empty() || !per_file_ignores.is_empty() || config.is_some() {
                out.gains.push(RuleGain { id: rule.id.clone(), from_set, ignore, per_file_ignores, config });
            }
            continue;
        }
        let id = format!("ruff-{}", selector.to_lowercase());
        if existing.rules.iter().chain(&existing.not_applicable_rules).any(|rule| rule.id == id) {
            return Err(format!(
                "the rule file already has a rule \"{id}\"; rename that rule, then import again."
            ));
        }
        let config = config.map(str::to_string);
        out.new_rules.push(NewRuffRule { id, check: selector.clone(), ignore, per_file_ignores, config });
    }
    let carried = |code: &String| parts.selectors.iter().any(|selector| covers(selector, code));
    out.not_carried = parts.ignore.iter().filter(|code| !carried(code)).map(|code| format!("ignore {code}")).collect();
    for (glob, codes) in &parts.per_file_ignores {
        let left = codes.iter().filter(|code| !carried(code));
        out.not_carried.extend(left.map(|code| format!("per-file-ignores {glob} {code}")));
    }
    Ok(out)
}

/// True when `selector` turns `code` on: `ALL` covers every code, any other selector the codes it begins.
fn covers(selector: &str, code: &str) -> bool {
    selector == "ALL" || code.starts_with(selector)
}
