//! `parse_cargo_metadata`: `cargo metadata`'s JSON, read into the workspace's packages, their names and their path
//! dependencies.

use super::{workspace_manifests, CargoPackage};
use crate::printed_start::printed_start;
use crate::types::ParseError;
use procio::Output;
use serde::Deserialize;
use std::path::PathBuf;

/// The part of `cargo metadata --format-version 1`'s JSON read here beyond the manifests.
#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

/// Every package must carry a `name` and a `dependencies` array: one that does not is output this reader cannot read,
/// never a package with no name or no path dependencies.
#[derive(Deserialize)]
struct Package {
    name: String,
    dependencies: Vec<Dependency>,
}

/// One dependency entry; only a path dependency carries a `path` (cargo leaves the key out for others).
#[derive(Deserialize)]
struct Dependency {
    path: Option<PathBuf>,
}

/// The packages in cargo metadata's output `out`, in cargo's order. A virtual workspace's own Cargo.toml is no package,
/// so it gives none. Output `workspace_manifests` refuses, or a package whose `dependencies` is missing or not an
/// array of entries whose `path`, where present, is a path or null, or whose `name` is missing or not a string, is a
/// `ParseError` quoting `printed_start`.
pub fn parse_cargo_metadata(out: &Output) -> Result<Vec<CargoPackage>, ParseError> {
    let manifests = workspace_manifests(out)?;
    let metadata: Metadata = serde_json::from_slice(&out.stdout).map_err(|_| ParseError {
        why: format!("cargo metadata printed a package whose name or dependencies cannot be read: {}", printed_start(out)),
    })?;
    Ok(manifests
        .into_iter()
        .zip(metadata.packages)
        .map(|(manifest, package)| CargoPackage {
            name: package.name,
            manifest,
            path_deps: package.dependencies.into_iter().filter_map(|dependency| dependency.path).collect(),
        })
        .collect())
}
