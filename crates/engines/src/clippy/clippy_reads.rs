use super::cargo_root_with;
use crate::cargo_inputs::cargo_inputs;
use crate::reads_at::ReadsAt;
use crate::regular_text::regular_text;
use crate::sets_dir_threshold::sets_dir_threshold;
use crate::var_names::CLIPPY_CONF_DIR;
use rules::Rule;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub(crate) fn clippy_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let root_for = |file: &Path| cargo_root_with(file, |p| regular_text(p, at.fs).is_some()).map(Path::to_path_buf);
    let Some(root) = root_for(at.folder) else { return Vec::new() };
    let mut roots = BTreeSet::from([root.clone()]);
    for file in at.files {
        if let Some(dir) = at.folder.join(file.as_str()).parent() {
            roots.extend(root_for(dir));
        }
    }
    let manifests: Vec<_> = roots.iter().map(|dir| dir.join("Cargo.toml")).collect();
    let mut paths = cargo_inputs(at, &root, &manifests);
    if sets_dir_threshold(rule) {
        return paths;
    }
    if let Some(dir) = (at.env)(CLIPPY_CONF_DIR) {
        roots = BTreeSet::from([root.join(dir)]);
    }
    for start in roots {
        paths.extend(start.ancestors().flat_map(|dir| [dir.join(".clippy.toml"), dir.join("clippy.toml")])
            .find(|path| regular_text(path, at.fs).is_some()));
    }
    paths
}
