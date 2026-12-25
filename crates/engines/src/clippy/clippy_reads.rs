use super::cargo_root;
use crate::cargo_inputs::cargo_inputs;
use crate::config_there::config_there;
use crate::held_reads::held_reads;
use crate::reads_at::ReadsAt;
use crate::sets_dir_threshold::sets_dir_threshold;
use crate::stop_text::stop_text;
use crate::var_names::CLIPPY_CONF_DIR;
use rules::Rule;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub(crate) fn clippy_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    let _ = (cargo_root, stop_text);
    let root_for = |dir: &Path| -> Result<Option<PathBuf>, String> {
        Ok(dir.ancestors().find(|d| crate::is_file_at::is_file_at(at.fs, &d.join("Cargo.toml")).unwrap_or(false)).map(Path::to_path_buf))
    };
    let Some(root) = root_for(at.folder)? else { return Ok(Vec::new()) };
    let mut roots = BTreeSet::from([root.clone()]);
    for file in at.files {
        if let Some(dir) = at.folder.join(file.as_str()).parent() {
            roots.extend(root_for(dir)?);
        }
    }
    let manifests: Vec<_> = roots.iter().map(|dir| dir.join("Cargo.toml")).collect();
    let mut paths = cargo_inputs(at, &root, &manifests)?;
    if sets_dir_threshold(rule) {
        return Ok(paths);
    }
    if let Some(dir) = (at.env)(CLIPPY_CONF_DIR) {
        roots = BTreeSet::from([root.join(dir)]);
    }
    let configs = roots.iter().filter_map(|start| {
        start.ancestors().flat_map(|dir| [dir.join(".clippy.toml"), dir.join("clippy.toml")])
            .find(|path| config_there(path, at.fs))
    });
    paths.extend(held_reads(configs, at.fs)?);
    Ok(paths)
}
