use crate::reads_at::ReadsAt;
use crate::regular_text::regular_text;
use crate::var_names::CARGO_HOME;
use crate::HOME_VAR;
use std::path::{Path, PathBuf};

pub(crate) fn cargo_inputs(at: &ReadsAt, cwd: &Path, manifests: &[PathBuf]) -> Vec<PathBuf> {
    let home = (at.env)(CARGO_HOME).filter(|s| !s.is_empty()).map(|dir| cwd.join(dir))
        .or_else(|| (at.env)(HOME_VAR).map(|dir| cwd.join(dir).join(".cargo")));
    let mut paths = Vec::new();
    for dir in cwd.ancestors().map(|dir| dir.join(".cargo")).chain(home) {
        paths.extend(["config", "config.toml"].map(|name| dir.join(name)).into_iter()
            .find(|path| regular_text(path, at.fs).is_some()));
    }
    for manifest in manifests {
        let Some(text) = regular_text(manifest, at.fs) else { continue };
        paths.push(manifest.clone());
        paths.extend(workspace(at, manifest, &text));
    }
    paths
}

fn workspace(at: &ReadsAt, manifest: &Path, text: &str) -> Option<PathBuf> {
    let table = text.parse::<toml::Table>().ok()?;
    if table.contains_key("workspace") {
        return None;
    }
    let dir = manifest.parent()?;
    if let Some(root) = table.get("package").and_then(|p| p.get("workspace")).and_then(toml::Value::as_str) {
        let path = dir.join(root).join("Cargo.toml");
        return regular_text(&path, at.fs).map(|_| path);
    }
    dir.ancestors().skip(1).map(|dir| dir.join("Cargo.toml")).find(|path| {
        regular_text(path, at.fs).and_then(|text| text.parse::<toml::Table>().ok()).is_some_and(|t| t.contains_key("workspace"))
    })
}
