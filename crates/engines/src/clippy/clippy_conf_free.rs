use super::cargo_root;
use crate::cargo_metadata::{cargo_metadata_cmd, workspace_manifests};
use crate::host::Host;
use crate::ran::ran;
use ports::{FileKind, Files};
use std::path::Path;

pub(crate) fn clippy_conf_free(folder: &Path, host: &Host) -> bool {
    let Some(root) = cargo_root(folder, host.ports.files) else { return false };
    let Ok(out) = ran(&cargo_metadata_cmd(&root, None), host) else { return false };
    match workspace_manifests(&out) {
        Ok(manifests) if !manifests.is_empty() => !manifests
            .iter()
            .filter_map(|manifest| manifest.parent())
            .any(|dir| dir.ancestors().any(|ancestor| holds_conf(ancestor, host.ports.files))),
        _ => false,
    }
}

fn holds_conf(dir: &Path, files: &dyn Files) -> bool {
    ["clippy.toml", ".clippy.toml"]
        .iter()
        .any(|name| files.read_info(&dir.join(name)).is_ok_and(|info| info.kind == FileKind::File))
}
