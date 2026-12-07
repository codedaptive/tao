//! `parse_cargo_metadata`: `cargo metadata`'s JSON, read into the workspace's packages, their names, their ids, which
//! of them are default members, and their path dependencies.

use super::{workspace_manifests, CargoPackage};
use crate::printed_start::printed_start;
use crate::types::ParseError;
use procio::Output;
use serde::Deserialize;
use std::path::PathBuf;

/// The part of `cargo metadata --format-version 1`'s JSON read here beyond the manifests. `workspace_default_members`
/// is required: cargo before 1.71 does not print it, and its absence is never read as "every member is a default".
#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
    workspace_default_members: Vec<String>,
}

/// Every package must carry a `name`, an `id` and a `dependencies` array: one that does not is output this reader
/// cannot read, never a package with no name, no id or no path dependencies.
#[derive(Deserialize)]
struct Package {
    name: String,
    id: String,
    dependencies: Vec<Dependency>,
}

/// One dependency entry; only a path dependency carries a `path` (cargo leaves the key out for others).
#[derive(Deserialize)]
struct Dependency {
    path: Option<PathBuf>,
}

/// The packages in cargo metadata's output `out`, in cargo's order, each `default` when its `id` is in the output's
/// `workspace_default_members`. A virtual workspace's own Cargo.toml is no package, so it gives none. Output
/// `workspace_manifests` refuses, output with no `workspace_default_members` array of strings, or a package whose
/// `dependencies` is missing or not an array of entries whose `path`, where present, is a path or null, or whose
/// `name` or `id` is missing or not a string, is a `ParseError` quoting `printed_start`.
pub fn parse_cargo_metadata(out: &Output) -> Result<Vec<CargoPackage>, ParseError> {
    let manifests = workspace_manifests(out)?;
    let metadata: Metadata = serde_json::from_slice(&out.stdout).map_err(|_| ParseError {
        why: format!(
            "cargo metadata printed a package whose name, id or dependencies, or workspace_default_members, cannot be read: {}",
            printed_start(out)
        ),
    })?;
    let defaults = metadata.workspace_default_members;
    Ok(manifests
        .into_iter()
        .zip(metadata.packages)
        .map(|(manifest, package)| CargoPackage {
            name: package.name,
            default: defaults.contains(&package.id),
            id: package.id,
            manifest,
            path_deps: package.dependencies.into_iter().filter_map(|dependency| dependency.path).collect(),
        })
        .collect())
}
