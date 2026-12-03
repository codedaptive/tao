//! `parts_below`: the plain-name components of a rule YAML path below the rule file's folder.

use crate::outside::outside;
use std::path::Path;

/// The plain-name components of `path` below `folder`, or the outside-the-folder refusal.
pub(crate) fn parts_below<'a>(folder: &Path, path: &'a Path, check: &str) -> Result<Vec<&'a std::ffi::OsStr>, String> {
    use std::path::Component;
    path.strip_prefix(folder)
        .map_err(|_| outside(check))?
        .components()
        .map(|part| match part {
            Component::Normal(name) => Ok(name),
            _ => Err(outside(check)),
        })
        .collect()
}
