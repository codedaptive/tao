//! `ruff_config_naming`: the ruff rules whose `config` names a given file, the import's refusal check
//! (SPEC-engine-settings, 2: a ruff rule whose `config` names the project's settings file).

use rules::{Engine, RuleFile};
use std::path::{Component, Path, PathBuf};

/// The ids of the ruff rules, `rule_file.rules` then `rule_file.not_applicable_rules`, whose `config`, joined to
/// `rule_file.folder`, is `file`. Both sides are normalized lexically (`.` dropped, `..` taking off the folder before
/// it) without touching the disk, so a symbolic link is not followed.
pub(crate) fn ruff_config_naming(rule_file: &RuleFile, file: &Path) -> Vec<String> {
    let wanted = lexical(file);
    rule_file
        .rules
        .iter()
        .chain(&rule_file.not_applicable_rules)
        .filter(|rule| rule.engine == Engine::Ruff)
        .filter(|rule| rule.config.as_ref().is_some_and(|config| lexical(&rule_file.folder.join(config)) == wanted))
        .map(|rule| rule.id.clone())
        .collect()
}

/// `path` with `.` dropped and each `..` taking off the named folder before it; a `..` with none before it is kept.
fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir if matches!(out.components().next_back(), Some(Component::Normal(_))) => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}
