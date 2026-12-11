//! `ruff_settings_loosenings`: the project's ruff settings file changed since the base, once for each ruff rule.

use super::ruff_settings_bytes::ruff_settings_bytes;
use super::ruff_settings_search::ruff_settings_search;
use ccvcslib::VcsError;
use rules::{Engine, Loosening, LooseningKind, RuleFile};
use std::path::{Component, Path};

/// The project's ruff settings found on one side: the path relative to the repository's top, the path as the rule
/// file's folder sees it, and the bytes that count (`ruff_settings_bytes`).
type Found = (String, String, Vec<u8>);

/// What the project's ruff settings loosened since the base (SPEC-engine-settings, 1, "What the merge adds to
/// `--loosened`"). On each side the settings are found by `ruff_settings_search` from `folder`, the rule file's
/// folder relative to the repository's top (`.` at the top); a `pyproject.toml` that does not read or cut counts
/// whole (`ruff_settings_bytes`). `at_base` reads a path relative to the top at the base, `at_now` in the working
/// tree. They differ when the found paths differ or their counted bytes do, one missing among them; then each ruff
/// rule of `now`, in its order, that `base` has by the same id gets a
/// ConfigFileChanged, `before` None and `after` now's file as the rule file's folder sees it (`ruff.toml`,
/// `../pyproject.toml`), base's when now has none, with that file's path relative to the top, so the caller reads its
/// history there. A rule that `listed` (`file_bytes_loosenings`' list) already gives a ConfigFileChanged for the same
/// file, through its `config`, is left out, so no file is listed twice for one rule. Err is `at_base`'s.
pub(crate) fn ruff_settings_loosenings(
    base: &RuleFile,
    now: &RuleFile,
    folder: &str,
    at_base: &dyn Fn(&str) -> Result<Option<Vec<u8>>, VcsError>,
    at_now: &dyn Fn(&str) -> Option<Vec<u8>>,
    listed: &[(Loosening, String)],
) -> Result<Vec<(Loosening, String)>, VcsError> {
    let ids: Vec<&str> = now
        .rules
        .iter()
        .filter(|rule| rule.engine == Engine::Ruff && base.rules.iter().any(|earlier| earlier.id == rule.id))
        .map(|rule| rule.id.as_str())
        .collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let earlier = search(folder, at_base)?;
    let later = search(folder, &|path| Ok(at_now(path)))?;
    if earlier == later {
        return Ok(Vec::new());
    }
    let Some((read, after, _)) = later.or(earlier) else { return Ok(Vec::new()) };
    let already = |id: &str| {
        listed.iter().any(|(l, read)| {
            l.kind == LooseningKind::ConfigFileChanged && l.about == id && same_path(read, &after)
        })
    };
    Ok(ids
        .into_iter()
        .filter(|id| !already(id))
        .map(|id| {
            let kind = LooseningKind::ConfigFileChanged;
            (Loosening { kind, about: id.to_string(), before: None, after: Some(after.clone()) }, read.clone())
        })
        .collect())
}

/// The project's ruff settings as `read` finds them from `folder` up to the top; None when no folder holds them.
fn search(
    folder: &str,
    read: &dyn Fn(&str) -> Result<Option<Vec<u8>>, VcsError>,
) -> Result<Option<Found>, VcsError> {
    let Some((file, up, bytes)) = ruff_settings_search(Path::new(folder), &|path| read(&path.to_string_lossy()))?
    else {
        return Ok(None);
    };
    let path = file.to_string_lossy().into_owned();
    let seen = format!("{}{}", "../".repeat(up), file.file_name().unwrap_or_default().to_string_lossy());
    Ok(ruff_settings_bytes(&path, Some(bytes)).map(|counted| (path, seen, counted)))
}

/// Whether `a` and `b` name the same path once `.` parts are dropped (`./ruff.toml` is `ruff.toml`).
fn same_path(a: &str, b: &str) -> bool {
    let parts = |p| Path::new(p).components().filter(|c| *c != Component::CurDir);
    parts(a).eq(parts(b))
}
