//! `run_swift_package`: swift-package's flow for one rule. It runs SwiftPM and git and reads the disk, so its test is
//! the zone integration test tests/layers.rs and it has no unit-test sibling.

use super::is_swift_manifest;
use crate::entry::{param_why, Entry};
use crate::git::rule_params;
use crate::host::Host;
use crate::layers::{layer_hits, manifests_in_scope, read_layers, LayerPackage};
use crate::parse_failed::parse_failed;
use crate::periphery::{answered, dump_package_cmd, local_dependencies, ScratchDir};
use crate::types::{Hit, Stop};
use rules::Rule;
use std::path::{Path, PathBuf};

/// The hits of `rule` under `folder` (canonical); a `RunFn`, the flow of `SWIFT_PACKAGE`. The central `refused` has
/// already settled the rule's refusals. Each step can stop the rule:
/// 1. the params, the rule's table turned into one JSON object by `rule_params` (or its `Stop`), are read with
///    `read_layers`: a param it cannot read is `Failed` with no exit code and `param_why`'s text;
/// 2. the rule's Package.swift files (`manifests_in_scope`), sorted, or its `Stop`;
/// 3. a new scratch folder (`ScratchDir`), whose `build` is every dump-package's scratch path, so SwiftPM's build
///    folder is the scratch folder rather than the package's `.build`; one that cannot be made is `Failed`;
/// 4. for each manifest (canonicalized; one that cannot be is `Failed` naming it), `dump_package_cmd` in its folder
///    through `answered`, so a non-zero exit is `Failed` with its stderr; output `local_dependencies` cannot read is
///    `parse_failed`'s `Failed`;
/// 5. the packages' path dependencies judged by `layer_hits`.
///
/// Nothing goes through `check_run`, so no check run is counted and `host.raw_chars` stays `None`. Once made, the
/// scratch folder is removed when the flow returns, whichever step ends it.
pub(crate) fn run_swift_package(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let params = rule_params(entry, rule)?;
    let spec = read_layers(&params).map_err(|err| Stop::Failed { code: None, stderr: param_why(entry.name, err) })?;
    let manifests = manifests_in_scope(rule, folder, is_swift_manifest)?;
    let scratch = ScratchDir::new().map_err(|err| Stop::Failed {
        code: None,
        stderr: format!("cannot make a scratch folder for swift-package: {err}"),
    })?;
    let build = scratch.path.join("build");
    let mut packages: Vec<LayerPackage> = Vec::new();
    for rel in manifests {
        let manifest = std::fs::canonicalize(folder.join(&rel)).map_err(|err| Stop::Failed {
            code: None,
            stderr: format!("cannot read {}: {err}", rel.display()),
        })?;
        let dir = manifest.parent().unwrap_or(folder);
        let out = answered(&dump_package_cmd(dir, &build), host)?;
        let deps = local_dependencies(&out).map_err(|err| parse_failed(&out, err))?;
        packages.push(LayerPackage { manifest, deps: deps.into_iter().map(canonical).collect() });
    }
    Ok(layer_hits(&spec, folder, &packages))
}

/// `path` canonicalized, or as given when it cannot be (a path dependency that does not exist).
fn canonical(path: PathBuf) -> PathBuf {
    std::fs::canonicalize(&path).unwrap_or(path)
}
