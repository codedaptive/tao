//! `rebased_silencer`: a Tao per-file silencer with its glob moved to the folder ruff runs in.

use super::{Silencer, SilencerSource};
use std::path::{Component, Path};

/// `silencer`, with its glob rebased from `folder` (the rule file's canonical folder, where Tao's `per_file_ignores`
/// globs are written from) to `cwd` (the folder ruff runs in, where ruff resolves a glob given on its command line).
/// Only a Tao glob holding a '/' that does not lead it is rebased: it gets the path from `cwd` to `folder` and a '/'
/// in front, one ".." per component of `cwd` past the two paths' common part, then `folder`'s remaining components.
/// A glob with no '/' (`*.pyi`, `*`) matches by file name at any depth under the targets, so it stays as written; a
/// leading '/' is already absolute; a Project silencer's glob stays as written, since with `--config` ruff resolves
/// the per-file globs of that file and of every file it extends from the folder it runs in. Both paths are normalized lexically,
/// never on the disk: `cwd` may be a joined path such as `<folder>/cfg/..`. The same folder gives an empty path and the glob unchanged.
pub(crate) fn rebased_silencer(silencer: &Silencer, folder: &Path, cwd: &Path) -> Silencer {
    let mut rebased = silencer.clone();
    let Some(glob) = silencer.glob.as_deref() else { return rebased };
    if silencer.source != SilencerSource::Tao || !glob.contains('/') || glob.starts_with('/') {
        return rebased;
    }
    let (folder, cwd) = (normalized(folder), normalized(cwd));
    let common = folder.iter().zip(&cwd).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<&str> = vec![".."; cwd.len() - common];
    parts.extend(folder[common..].iter().map(String::as_str));
    if !parts.is_empty() {
        rebased.glob = Some(format!("{}/{glob}", parts.join("/")));
    }
    rebased
}

/// `path`'s normal components, with each '.' dropped and each '..' taking off the component before it.
fn normalized(path: &Path) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
            Component::ParentDir => {
                parts.pop();
            }
            Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
        }
    }
    parts
}
