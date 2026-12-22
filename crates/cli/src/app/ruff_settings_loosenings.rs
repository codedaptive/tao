use super::ruff_settings_bytes::ruff_settings_bytes;
use super::ruff_settings_search::ruff_settings_search;
use ports::RepoError;
use rules::{Engine, Loosening, LooseningKind, RelPath, RuleFile};
use std::path::{Component, Path};

/// The project's ruff settings found on one side: the path relative to the repository's top, the path as the rule
/// file's folder sees it, and the bytes that count (`ruff_settings_bytes`).
type Found = (String, String, Vec<u8>);

pub(crate) fn ruff_settings_loosenings(
    base: &RuleFile,
    now: &RuleFile,
    folder: &str,
    at_base: &dyn Fn(&str) -> Result<Option<Vec<u8>>, RepoError>,
    at_now: &dyn Fn(&str) -> Option<Vec<u8>>,
    listed: &[(Loosening, String)],
) -> Result<Vec<(Loosening, String)>, RepoError> {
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

fn search(
    folder: &str,
    read: &dyn Fn(&str) -> Result<Option<Vec<u8>>, RepoError>,
) -> Result<Option<Found>, RepoError> {
    let slashed = |path: &Path| RelPath::from_path(path).as_str().to_owned();
    let Some((file, up, bytes)) = ruff_settings_search(Path::new(folder), &|path| read(&slashed(path)))? else {
        return Ok(None);
    };
    let path = slashed(&file);
    let seen = format!("{}{}", "../".repeat(up), file.file_name().unwrap_or_default().to_string_lossy());
    Ok(ruff_settings_bytes(&path, Some(bytes)).map(|counted| (path, seen, counted)))
}

/// Whether `a` and `b` name the same path once `.` parts are dropped (`./ruff.toml` is `ruff.toml`).
fn same_path(a: &str, b: &str) -> bool {
    let parts = |p| Path::new(p).components().filter(|c| *c != Component::CurDir);
    parts(a).eq(parts(b))
}
