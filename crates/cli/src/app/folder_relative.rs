//! `folder_relative`: a file a rule names, relative to the rule file's folder, when it lies inside the repository.

use std::path::{Component, Path};

/// `file` relative to `folder`, its parts joined with `/` (git's form on every platform): one `..` for each part of
/// `folder` past the parts it shares with `file`, then the rest of `file`; `"."` when `file` is `folder`. None when
/// `file` does not lie under `top`, compared component by component, so `/repo2/x` is not under `/repo` and on
/// Windows the prefix (a drive, or a verbatim `\\?\C:`) is compared as std parses it. Pure: the caller canonicalizes
/// all three, so they are absolute, have symlinks resolved and share one path form (macOS reaches a temp folder as
/// both `/var` and `/private/var`; on Windows `canonicalize` gives `\\?\C:\` where a rule names `C:\`).
pub(crate) fn folder_relative(top: &Path, folder: &Path, file: &Path) -> Option<String> {
    file.strip_prefix(top).ok()?;
    let folder: Vec<Component> = folder.components().collect();
    let file: Vec<Component> = file.components().collect();
    let shared = folder.iter().zip(&file).take_while(|(a, b)| a == b).count();
    let ups = (shared..folder.len()).map(|_| "..".to_string());
    let rest = file[shared..].iter().map(|part| part.as_os_str().to_string_lossy().into_owned());
    let parts: Vec<String> = ups.chain(rest).collect();
    Some(if parts.is_empty() { ".".to_string() } else { parts.join("/") })
}
