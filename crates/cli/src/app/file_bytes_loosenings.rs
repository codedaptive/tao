//! `file_bytes_loosenings`: the files a rule names whose bytes changed since the base, the paths unchanged.

use ccvcslib::VcsError;
use rules::{Engine, Loosening, LooseningKind, Rule, RuleFile};

/// For each rule in force at `base`, in its order, that `now` has by the same id (SPEC-baseline, "What a change
/// loosened"): CheckFileChanged when both are ast-grep rules with the repository's own YAML (`embedded_text` None, so
/// not a set's) and the same `check`, and that file's bytes differ; then ConfigFileChanged when both name the same
/// `config` and that file's bytes differ. A file missing on one side differs. `before` is None and `after` the path.
/// Paths are relative to the rule file's folder: `at_base` reads one at the base (its git error is returned), `at_now`
/// in the working tree (None when it cannot be read).
pub(crate) fn file_bytes_loosenings(
    base: &RuleFile,
    now: &RuleFile,
    at_base: &dyn Fn(&str) -> Result<Option<Vec<u8>>, VcsError>,
    at_now: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> Result<Vec<Loosening>, VcsError> {
    let own_yaml = |rule: &Rule| rule.engine == Engine::AstGrep && rule.embedded_text.is_none();
    let changed = |path: &str| -> Result<bool, VcsError> { Ok(at_base(path)? != at_now(path)) };
    let mut found = Vec::new();
    for earlier in &base.rules {
        let Some(later) = now.rules.iter().find(|later| later.id == earlier.id) else {
            continue;
        };
        if own_yaml(earlier) && own_yaml(later) && earlier.check == later.check && changed(&earlier.check)? {
            found.push(file_loosening(LooseningKind::CheckFileChanged, earlier, &earlier.check));
        }
        if let (Some(config), Some(now_config)) = (&earlier.config, &later.config) {
            if config == now_config && changed(config)? {
                found.push(file_loosening(LooseningKind::ConfigFileChanged, earlier, config));
            }
        }
    }
    Ok(found)
}

/// The loosening of `kind` about `rule` whose file is `path`.
fn file_loosening(kind: LooseningKind, rule: &Rule, path: &str) -> Loosening {
    Loosening { kind, about: rule.id.clone(), before: None, after: Some(path.to_string()) }
}
