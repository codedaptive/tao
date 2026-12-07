//! `file_bytes_loosenings`: the files a rule names whose bytes changed since the base, the paths unchanged.

use crate::UsageError;
use ccvcslib::VcsError;
use rules::{Engine, Loosening, LooseningKind, Rule, RuleFile};
use std::path::Path;

/// The fix for a file a rule names that cctao cannot read at the base (SPEC-cli, `cctao rules`).
const KEEP_INSIDE: &str =
    "Keep each file a rule's check or config names inside the repository, or leave --loosened out.";

/// For each rule in force at `base`, in its order, that `now` has by the same id (SPEC-baseline, "What a change
/// loosened"): CheckFileChanged when both are ast-grep rules with the repository's own YAML (`embedded_text` None, so
/// not a set's) and the same `check`, and that file's bytes differ; then ConfigFileChanged when both name the same
/// `config` and that file's bytes differ. A file missing on one side differs. `before` is None and `after` the path.
/// Paths are relative to the rule file's folder: `at_base` reads one at the base, `at_now` in the working tree (None
/// when it cannot be read). Err is a usage error naming the rule and the file: an absolute path, which git keeps no
/// copy of and `at_base` is never asked for, or `at_base`'s git error (a file above the repository's top among them).
pub(crate) fn file_bytes_loosenings(
    base: &RuleFile,
    now: &RuleFile,
    at_base: &dyn Fn(&str) -> Result<Option<Vec<u8>>, VcsError>,
    at_now: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> Result<Vec<Loosening>, UsageError> {
    let own_yaml = |rule: &Rule| rule.engine == Engine::AstGrep && rule.embedded_text.is_none();
    let changed = |id: &str, file: &str| -> Result<bool, UsageError> {
        if Path::new(file).is_absolute() || Path::new(file).has_root() {
            return Err(unreadable(format!("rule {id}: git has no copy of {file} at the base: it is an absolute path")));
        }
        let bytes = at_base(file)
            .map_err(|g| unreadable(format!("rule {id}: git could not read {file} at the base: {g}")))?;
        Ok(bytes != at_now(file))
    };
    let mut found = Vec::new();
    for earlier in &base.rules {
        let Some(later) = now.rules.iter().find(|later| later.id == earlier.id) else {
            continue;
        };
        let same_yaml = own_yaml(earlier) && own_yaml(later) && earlier.check == later.check;
        if same_yaml && changed(&earlier.id, &earlier.check)? {
            found.push(file_loosening(LooseningKind::CheckFileChanged, earlier, &earlier.check));
        }
        if let (Some(config), Some(now_config)) = (&earlier.config, &later.config) {
            if config == now_config && changed(&earlier.id, config)? {
                found.push(file_loosening(LooseningKind::ConfigFileChanged, earlier, config));
            }
        }
    }
    Ok(found)
}

/// The usage error `what` with the fix every unreadable file a rule names shares.
fn unreadable(what: String) -> UsageError {
    UsageError { what, fix: KEEP_INSIDE.to_string() }
}

/// The loosening of `kind` about `rule` whose file is `path`.
fn file_loosening(kind: LooseningKind, rule: &Rule, path: &str) -> Loosening {
    Loosening { kind, about: rule.id.clone(), before: None, after: Some(path.to_string()) }
}
