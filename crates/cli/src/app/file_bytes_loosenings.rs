use crate::UsageError;
use ports::RepoError;
use rules::{Engine, Loosening, LooseningKind, Rule, RuleFile};
use std::path::{Component, Path};

/// The fix for a file a rule names that cctao cannot read at the base (SPEC-cli, `cctao rules`).
const KEEP_INSIDE: &str =
    "Keep each file a rule's check or config names inside the repository, or leave --loosened out.";

pub(crate) fn file_bytes_loosenings(
    base: &RuleFile,
    now: &RuleFile,
    at_base: &dyn Fn(&str) -> Result<Option<Vec<u8>>, RepoError>,
    at_now: &dyn Fn(&str) -> Option<Vec<u8>>,
    inside: &dyn Fn(&str) -> Result<Option<String>, RepoError>,
) -> Result<Vec<(Loosening, String)>, UsageError> {
    let own_yaml = |rule: &Rule| rule.engine == Engine::AstGrep && rule.embedded_text.is_none();
    let changed = |id: &str, file: &str| -> Result<Option<String>, UsageError> {
        let git = |g: RepoError| unreadable(format!("rule {id}: git could not read {file} at the base: {g}"));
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
