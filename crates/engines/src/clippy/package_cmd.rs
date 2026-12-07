//! `package_cmd`: clippy's check run narrowed to the Cargo packages that hold the paths a check is given.

use crate::cargo_metadata::{cargo_metadata_cmd, parse_cargo_metadata, CargoPackage};
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::ran::ran;
use crate::types::Stop;
use procio::Cmd;
use rules::{RelPath, NO_FILE_UNDER_PATHS_WHY};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// `cmd`, clippy's check run in the Cargo root `root`, narrowed to `host.only` (relative to `folder`, the rule file's
/// folder): with `host.only` empty, `cmd` unchanged and nothing runs. Otherwise `cargo metadata` (`cargo_metadata_cmd`)
/// runs in `root` through `ran`, not counted, and its packages are read by `parse_cargo_metadata`; output it cannot
/// read is `parse_failed`'s `Failed`. Each path given is held by the package whose folder (its manifest's,
/// canonicalized when it can be) is the nearest at or above the path, and by every package whose folder lies under it.
/// Of those, only the default members are named: the packages that answer lists as `workspace_default_members`, which
/// are the packages a cargo run in `root` with no `-p` selects, so the packages the whole run lints. `-p <name>` for
/// each, in the order of the paths, each package once, goes ahead of the first `--`, so cargo lints only those
/// packages and builds what they depend on. A path in no default member names none: it lies in no workspace package,
/// or only in one the whole run leaves out (a member not in `default-members`, or, when `root` is a member's folder,
/// any member but the package at `root`), so the whole run reports nothing there either. When no path names a
/// package, the rule is `Stop::NoFiles` with `NO_FILE_UNDER_PATHS_WHY`: no file clippy checks lies under the paths,
/// and nothing more runs.
pub(crate) fn package_cmd(mut cmd: Cmd, root: &Path, folder: &Path, host: &Host) -> Result<Cmd, Stop> {
    if host.only.is_empty() {
        return Ok(cmd);
    }
    let out = ran(&cargo_metadata_cmd(root, None), host)?;
    let packages = parse_cargo_metadata(&out).map_err(|err| parse_failed(&out, err))?;
    let names = package_names(&packages, folder, host.only);
    if names.is_empty() {
        return Err(Stop::NoFiles { why: NO_FILE_UNDER_PATHS_WHY.to_string() });
    }
    let at = cmd.args.iter().position(|arg| arg == "--").unwrap_or(cmd.args.len());
    cmd.args.splice(at..at, names.into_iter().flat_map(|name| [OsString::from("-p"), OsString::from(name)]));
    Ok(cmd)
}

/// The names of the default members holding each of `only` under `folder`, in order, each once.
fn package_names(packages: &[CargoPackage], folder: &Path, only: &[RelPath]) -> Vec<String> {
    let folders: Vec<(PathBuf, &CargoPackage)> = packages
        .iter()
        .filter_map(|package| {
            let manifest = std::fs::canonicalize(&package.manifest).unwrap_or_else(|_| package.manifest.clone());
            manifest.parent().map(|dir| (dir.to_path_buf(), package))
        })
        .collect();
    let mut names: Vec<String> = Vec::new();
    for entry in only {
        let path = folder.join(entry.as_str());
        let above = folders.iter().filter(|(dir, _)| path.starts_with(dir));
        let nearest = above.max_by_key(|(dir, _)| dir.components().count());
        let below = folders.iter().filter(|(dir, _)| dir.starts_with(&path));
        for (_, package) in nearest.into_iter().chain(below).filter(|(_, package)| package.default) {
            if !names.contains(&package.name) {
                names.push(package.name.clone());
            }
        }
    }
    names
}
