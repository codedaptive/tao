//! `run_cargo_metadata`: cargo-metadata's flow for one rule. It runs cargo and git and reads the disk, so its test is
//! the zone integration test tests/layers.rs and it has no unit-test sibling.

use super::{cargo_metadata_cmd, is_cargo_manifest, parse_cargo_metadata};
use crate::entry::{param_why, Entry};
use crate::git::rule_params;
use crate::host::Host;
use crate::layers::{layer_hits, manifests_in_scope, read_layers, LayerPackage};
use crate::parse_failed::parse_failed;
use crate::periphery::answered;
use crate::types::{Hit, Stop};
use rules::Rule;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// The hits of `rule` under `folder` (canonical); a `RunFn`, the flow of `CARGO_METADATA`. The central `refused` has
/// already settled the rule's refusals. Each step can stop the rule:
/// 1. the params, the rule's table turned into one JSON object by `rule_params` (or its `Stop`), are read with
///    `read_layers`: a param it cannot read is `Failed` with no exit code and `param_why`'s text;
/// 2. the rule's Cargo.toml files (`manifests_in_scope`), sorted, or its `Stop`;
/// 3. for each one no earlier answer covered (compared canonical; one that cannot be canonicalized is `Failed`
///    naming it), `cargo_metadata_cmd` with its manifest, run in `folder` through `answered`, so a non-zero exit is
///    `Failed` with its stderr; output `parse_cargo_metadata` cannot read (a cargo before 1.71 prints no
///    `workspace_default_members`, which it requires) is `parse_failed`'s `Failed`. The answer
///    covers the manifest asked about and each package's manifest, so a workspace's answer covers every member;
/// 4. the packages' path dependencies judged by `layer_hits`.
///
/// Nothing goes through `check_run`, so no check run is counted and `host.raw_chars` stays `None`.
pub(crate) fn run_cargo_metadata(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let params = rule_params(entry, rule)?;
    let spec = read_layers(&params).map_err(|err| Stop::Failed { code: None, stderr: param_why(entry.name, err) })?;
    let mut covered: HashSet<PathBuf> = HashSet::new();
    let mut packages: Vec<LayerPackage> = Vec::new();
    for rel in manifests_in_scope(rule, folder, is_cargo_manifest)? {
        let manifest = std::fs::canonicalize(folder.join(&rel)).map_err(|err| Stop::Failed {
            code: None,
            stderr: format!("cannot read {}: {err}", rel.display()),
        })?;
        if covered.contains(&manifest) {
            continue;
        }
        let out = answered(&cargo_metadata_cmd(folder, Some(&manifest)), host)?;
        let answer = parse_cargo_metadata(&out).map_err(|err| parse_failed(&out, err))?;
        // A package is kept the first time an answer names it; the manifest asked about is marked covered after its
        // packages, so the package it is itself is kept.
        for package in answer {
            let manifest = canonical(package.manifest);
            if covered.insert(manifest.clone()) {
                packages.push(LayerPackage { manifest, deps: package.path_deps.into_iter().map(canonical).collect() });
            }
        }
        covered.insert(manifest);
    }
    Ok(layer_hits(&spec, folder, &packages))
}

/// `path` canonicalized, or as given when it cannot be (a path dependency that does not exist).
fn canonical(path: PathBuf) -> PathBuf {
    std::fs::canonicalize(&path).unwrap_or(path)
}
