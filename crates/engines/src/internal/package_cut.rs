//! `package_cut`: a rule's checked files cut to the paths a narrowed run was given, widened to whole packages for an
//! engine that checks a package at a time, and for ruff to the folders it was given.

use crate::cargo_metadata::is_cargo_manifest;
use crate::covers::covers;
use crate::kept_by::kept_by;
use crate::ruff::ruff_folders;
use rules::{Engine, RelPath};
use std::collections::HashSet;
use std::path::Path;

/// `files` (a rule's checked files, relative to the rule file's folder), in their order, cut to those a run of
/// `engine` narrowed to `only` checks: each file some entry of `only` `covers`, and, for an engine that checks whole
/// packages, each file in the same package as such a file; for ruff, each file under the folders it was given.
/// `only` empty gives `files` unchanged. Pure: it reads only `listing` (the folder's listed files).
/// - clippy (`-p <package>`): a file's package is the folder of the nearest `Cargo.toml` of `listing` at or above it;
///   files with none listed above them share one package, the one holding the rule file's folder. A clippy rule's
///   `files` come from the listing, which does not say which packages are workspace default members, so they hold
///   non-default members' files too, which the run does not lint: those lying under the paths stay in the result
///   (and, with `only` empty, those in the folder);
/// - golangci-lint (`./<folder>` per package): a file's package is the folder holding it, not the folders below it,
///   as Go's own packages are; a folder given covers what lies under it, as `./<folder>/...` does;
/// - ruff (given folders, `ruff_folders`): the entries of `only` are filtered as `narrow_paths` filters them, but a
///   folder is told from `listing`, not the disk: an entry that is no file of `listing` is taken as a folder (so a
///   listed folder whose files are gone from disk counts here, though `narrow_paths` drops it) and a listed file is
///   kept when `kept_by(Ruff)` keeps it (a listed file ruff does not check is dropped and widens nothing); a file
///   stays when one of their `ruff_folders` is `.` or `covers` it;
/// - any other engine checks only the files it is given.
pub(crate) fn package_cut(engine: Engine, listing: &[RelPath], files: Vec<RelPath>, only: &[RelPath]) -> Vec<RelPath> {
    if only.is_empty() {
        return files;
    }
    if matches!(engine, Engine::Ruff) {
        return ruff_cut(listing, files, only);
    }
    let under = |file: &RelPath| only.iter().any(|entry| covers(entry, file));
    let manifests: HashSet<&str> =
        listing.iter().map(RelPath::as_str).filter(|path| is_cargo_manifest(Path::new(path))).collect();
    let package = |file: &RelPath| package_of(engine, &manifests, file.as_str());
    let held: HashSet<String> = files.iter().filter(|file| under(file)).filter_map(&package).collect();
    files.into_iter().filter(|file| under(file) || package(file).is_some_and(|key| held.contains(&key))).collect()
}

/// The files of `files` under the folders a ruff run narrowed to `only` was given (`package_cut`'s ruff bullet).
fn ruff_cut(listing: &[RelPath], files: Vec<RelPath>, only: &[RelPath]) -> Vec<RelPath> {
    let listed: HashSet<&str> = listing.iter().map(RelPath::as_str).collect();
    let is_folder = |entry: &RelPath| !listed.contains(entry.as_str());
    let keep = kept_by(Engine::Ruff);
    let given = only.iter().filter(|entry| is_folder(entry) || keep(Path::new(entry.as_str()))).cloned().collect();
    let folders = ruff_folders(given, is_folder);
    let under = |file: &RelPath| folders.iter().any(|folder| folder.as_str() == "." || covers(folder, file));
    files.into_iter().filter(under).collect()
}

/// The key of the package holding `file` for `engine`, or None for an engine that checks only the files it is given:
/// clippy's is the path of the nearest listed manifest at or above `file` (empty when none is listed),
/// golangci-lint's the folder holding `file` (empty at the folder's top).
fn package_of(engine: Engine, manifests: &HashSet<&str>, file: &str) -> Option<String> {
    match engine {
        Engine::Clippy => {
            let manifest = folders_above(file).map(manifest_in).find(|manifest| manifests.contains(manifest.as_str()));
            Some(manifest.unwrap_or_default())
        }
        Engine::GolangciLint => folders_above(file).next(),
        _ => None,
    }
}

/// The folders holding `file`, nearest first, the folder's top (empty) last: `a/b/c.rs` gives `a/b`, `a`, ``.
fn folders_above(file: &str) -> impl Iterator<Item = String> + '_ {
    let cuts = file.match_indices('/').map(|(at, _)| at).collect::<Vec<_>>();
    cuts.into_iter().rev().map(|at| file[..at].to_string()).chain([String::new()])
}

/// The `Cargo.toml` path in `folder` (empty for the top).
fn manifest_in(folder: String) -> String {
    if folder.is_empty() {
        "Cargo.toml".to_string()
    } else {
        format!("{folder}/Cargo.toml")
    }
}
