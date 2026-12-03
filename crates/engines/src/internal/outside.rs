//! `outside`: the refusal text for an ast-grep rule YAML path outside the rule file's folder.

/// The outside-the-folder refusal, shared by `refused`, `rule_yaml_path` and `open_in_folder`.
pub(crate) fn outside(check: &str) -> String {
    format!("ast-grep rule {check} is outside the rule file's folder")
}
