use crate::ast_grep::{split_count_params, split_resolve_param};
use crate::entry::{flow_check, param_args, param_why, threshold_of};
use crate::entry_of::entry_of;
use crate::failed::failed;
use crate::outside::outside;
use crate::types::Stop;
use rules::{Engine, Rule};
use std::path::{Component, Path};

fn takes_no_config(engine: Engine) -> bool {
    matches!(
        engine,
        Engine::Pmd
            | Engine::Dart
            | Engine::Vulture
            | Engine::Periphery
            | Engine::CargoAudit
            | Engine::Clippy
            | Engine::AstGrep
            | Engine::Git
            | Engine::Markdownlint
            | Engine::CargoMetadata
            | Engine::SwiftPackage
            | Engine::Ripgrep
    )
}

pub(crate) fn refused(rule: &Rule) -> Option<Stop> {
    let entry = entry_of(rule.engine);
    if rule.config.is_some() && takes_no_config(rule.engine) {
        return Some(failed(format!("{} takes no config file; remove config from rule {}", entry.name, rule.id)));
    }
    if let Some(why) = (entry.refuse)(&rule.check).or_else(|| rule_yaml_refusal(rule)) {
        return Some(failed(why));
    }
    if let Err(err) = param_args(entry, &rule.params) {
        return Some(failed(param_why(entry.name, err)));
    }
    if let Err(err) = flow_check(entry, &rule.check, &rule.params) {
        return Some(failed(param_why(entry.name, err)));
    }
    if let Some(why) = resolve_params_refusal(rule).or_else(|| count_params_refusal(rule)) {
        return Some(failed(why));
    }
    match threshold_of(entry, &rule.check, &rule.params) {
        Err(err) => Some(failed(param_why(entry.name, err))),
        Ok(_) => None,
    }
}

/// The refusal of an ast-grep rule whose check, naming its rule YAML, is an absolute path or climbs above the rule
/// file's folder: read as text, each normal component goes down one folder, `..` up one and `.` nowhere, and a depth
/// below the folder at any step is outside it, even if a later component names the folder again. A rule whose YAML is
/// embedded reads no file, so its check is not a path.
fn rule_yaml_refusal(rule: &Rule) -> Option<String> {
    if rule.engine != Engine::AstGrep || rule.embedded_yaml().is_some() {
        return None;
    }
    let check = &rule.check;
    if Path::new(check).is_absolute() {
        return Some(format!("ast-grep rule {check} is an absolute path: a check names a file inside the rule file's folder"));
    }
    climbs_out(Path::new(check)).then(|| outside(check))
}

/// Whether the relative `path`'s depth goes below zero at any component.
fn climbs_out(path: &Path) -> bool {
    path.components()
        .try_fold(0usize, |depth, part| match part {
            Component::ParentDir => depth.checked_sub(1),
            Component::Normal(_) => Some(depth + 1),
            _ => Some(depth),
        })
        .is_none()
}

fn resolve_params_refusal(rule: &Rule) -> Option<String> {
    (rule.engine == Engine::AstGrep).then(|| split_resolve_param(&rule.params, &rule.check).err()).flatten()
}

fn count_params_refusal(rule: &Rule) -> Option<String> {
    (rule.engine == Engine::AstGrep).then(|| split_count_params(&rule.params, &rule.check).err()).flatten()
}
