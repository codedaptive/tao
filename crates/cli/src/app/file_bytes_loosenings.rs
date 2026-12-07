//! `file_bytes_loosenings`: the files a rule names whose bytes changed since the base, the paths unchanged.

use crate::UsageError;
use ccvcslib::VcsError;
use rules::{Engine, Loosening, LooseningKind, Rule, RuleFile};
use std::path::{Component, Path};

/// The fix for a file a rule names that cctao cannot read at the base (SPEC-cli, `cctao rules`).
const KEEP_INSIDE: &str =
    "Keep each file a rule's check or config names inside the repository, or leave --loosened out.";

/// For each rule in force at `base`, in its order, that `now` has by the same id (SPEC-baseline, "What a change
/// loosened"): CheckFileChanged when both are ast-grep rules with the repository's own YAML (`embedded_text` None, so
/// not a set's) and the same `check`, and that file's bytes differ; then ConfigFileChanged when both name the same
/// `config` and that file's bytes differ. A file missing on one side differs. `before` is None and `after` the path as
/// the rule names it; each loosening comes with the path it was read as, relative to the rule file's folder, so the
/// caller reads its history there. A relative path is read as it is; a rooted one through `inside`, which gives it
/// relative to the rule file's folder, Ok(None) when it lies outside the repository. `at_base` reads a path at the
/// base, `at_now` in the working tree (None when it cannot be read). Err is a usage error naming the rule and the
/// file: a rooted path outside the repository, `inside`'s git error, or `at_base`'s (a file above the repository's top
/// among them).
pub(crate) fn file_bytes_loosenings(
    base: &RuleFile,
    now: &RuleFile,
    at_base: &dyn Fn(&str) -> Result<Option<Vec<u8>>, VcsError>,
    at_now: &dyn Fn(&str) -> Option<Vec<u8>>,
    inside: &dyn Fn(&str) -> Result<Option<String>, VcsError>,
) -> Result<Vec<(Loosening, String)>, UsageError> {
    let own_yaml = |rule: &Rule| rule.engine == Engine::AstGrep && rule.embedded_text.is_none();
    // The path `file` is read as when its bytes changed since the base, None when they did not.
    let changed = |id: &str, file: &str| -> Result<Option<String>, UsageError> {
        let git = |g: VcsError| unreadable(format!("rule {id}: git could not read {file} at the base: {g}"));
        let read = if rooted(Path::new(file)) {
            inside(file).map_err(git)?.ok_or_else(|| {
                unreadable(format!("rule {id}: {file} has no copy in git at the base: it is outside the repository"))
            })?
        } else {
            file.to_string()
        };
        let bytes = at_base(&read).map_err(git)?;
        Ok((bytes != at_now(&read)).then_some(read))
    };
    let mut found = Vec::new();
    for earlier in &base.rules {
        let Some(later) = now.rules.iter().find(|later| later.id == earlier.id) else {
            continue;
        };
        let same_yaml = own_yaml(earlier) && own_yaml(later) && earlier.check == later.check;
        if same_yaml {
            if let Some(read) = changed(&earlier.id, &earlier.check)? {
                found.push((file_loosening(LooseningKind::CheckFileChanged, earlier, &earlier.check), read));
            }
        }
        let config = earlier.config.as_ref().filter(|&config| later.config.as_ref() == Some(config));
        if let Some(config) = config {
            if let Some(read) = changed(&earlier.id, config)? {
                found.push((file_loosening(LooseningKind::ConfigFileChanged, earlier, config), read));
            }
        }
    }
    Ok(found)
}

/// Whether `path` is rooted: absolute, from the root of the current drive (`\x`), or on a drive (`C:x`).
fn rooted(path: &Path) -> bool {
    path.is_absolute() || path.has_root() || matches!(path.components().next(), Some(Component::Prefix(_)))
}

/// The usage error `what` with the fix every unreadable file a rule names shares.
fn unreadable(what: String) -> UsageError {
    UsageError { what, fix: KEEP_INSIDE.to_string() }
}

/// The loosening of `kind` about `rule` whose file is `path`.
fn file_loosening(kind: LooseningKind, rule: &Rule, path: &str) -> Loosening {
    Loosening { kind, about: rule.id.clone(), before: None, after: Some(path.to_string()) }
}
