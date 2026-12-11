//! `new_rule_lines`: the lines of a new ruff rule's `[[rule]]` table.
//! Covered by import_rule_text_tests.rs (through import_rule_text).

use super::new_ruff_rule::NewRuffRule;
use super::params_lines::params_lines;
use super::toml_string::toml_string;

/// The `[[rule]]` table for `rule`, one line per key, without line endings: kind quality, severity warning, and the
/// fix `ruff-project` gives (SPEC-engine-settings, 2, Into the rule file).
pub(super) fn new_rule_lines(rule: &NewRuffRule) -> Vec<String> {
    let fix = format!("Follow ruff's advice for {}, or turn it off in tao.toml.", rule.check);
    let mut lines = vec![
        "[[rule]]".to_string(),
        format!("id = {}", toml_string(&rule.id)),
        "engine = \"ruff\"".to_string(),
        "kind = \"quality\"".to_string(),
        format!("check = {}", toml_string(&rule.check)),
        "severity = \"warning\"".to_string(),
        format!("fix = {}", toml_string(&fix)),
    ];
    lines.extend(rule.config.iter().map(|config| format!("config = {}", toml_string(config))));
    lines.extend(params_lines("params.", &rule.ignore, &rule.per_file_ignores));
    lines
}
