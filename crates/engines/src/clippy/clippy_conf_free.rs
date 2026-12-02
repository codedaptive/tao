//! `clippy_conf_free`: whether clippy reads no configuration file of the repository's own for a rule file's folder.
//! The `cargo metadata` command and the manifests reader are the cargo-metadata adapter's (`crate::cargo_metadata`).

use super::cargo_root;
use crate::cargo_metadata::{cargo_metadata_cmd, workspace_manifests};
use crate::host::Host;
use crate::ran::ran;
use std::path::Path;

/// True only when `folder` has a Cargo root, `cargo metadata` run there through `host` lists at least one package of
/// its workspace, and no package folder (each package's manifest's parent) nor any folder above it, up to the
/// filesystem root, holds a file named `clippy.toml` or `.clippy.toml`. It reads only each package's `manifest_path`
/// (`workspace_manifests`), so no other field of cargo's answer changes it. A shared clippy pass that sets
/// `CLIPPY_CONF_DIR` would hide such a file from every other lint of the pass and change their answers, so any failure
/// to tell (no Cargo root, the run failing, output that cannot be read, no packages) is false: the rule then runs alone.
pub(crate) fn clippy_conf_free(folder: &Path, host: &Host) -> bool {
    let Some(root) = cargo_root(folder) else { return false };
    let Ok(out) = ran(&cargo_metadata_cmd(&root, None), host) else { return false };
    match workspace_manifests(&out) {
        Ok(manifests) if !manifests.is_empty() => !manifests
            .iter()
            .filter_map(|manifest| manifest.parent())
            .any(|dir| dir.ancestors().any(holds_conf)),
        _ => false,
    }
}

fn holds_conf(dir: &Path) -> bool {
    ["clippy.toml", ".clippy.toml"].iter().any(|name| dir.join(name).is_file())
}
