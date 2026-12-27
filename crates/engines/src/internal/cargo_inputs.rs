use crate::config_there::config_there;
use crate::held_or_why::held_or_why;
use crate::held_reads::held_reads;
use crate::joined_unless_rooted::joined_unless_rooted;
use crate::reads_at::ReadsAt;
use crate::var_names::CARGO_HOME;
use crate::HOME_VAR;
use std::path::{Path, PathBuf};

pub(crate) fn cargo_inputs(at: &ReadsAt, cwd: &Path, manifests: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let home = (at.env)(CARGO_HOME).filter(|s| !s.is_empty()).map(|dir| joined_unless_rooted(cwd, &dir))
        .or_else(|| (at.env)(HOME_VAR).map(|dir| joined_unless_rooted(cwd, &dir).join(".cargo")));
    let configs = cwd.ancestors().map(|dir| dir.join(".cargo")).chain(home).filter_map(|dir| {
        ["config", "config.toml"].map(|name| dir.join(name)).into_iter().find(|path| config_there(path, at.fs))
    });
    let mut paths = held_reads(configs, at.fs)?;
    for manifest in manifests {
        let Some(text) = held_or_why(manifest, at.fs)? else { continue };
        paths.push(manifest.clone());
        paths.extend(workspace(at, manifest, &text)?);
    }
    Ok(paths)
}

fn workspace(at: &ReadsAt, manifest: &Path, text: &str) -> Result<Option<PathBuf>, String> {
    let Ok(table) = text.parse::<toml::Table>() else { return Ok(None) };
    if table.contains_key("workspace") {
        return Ok(None);
    }
    let Some(dir) = manifest.parent() else { return Ok(None) };
    if let Some(root) = table.get("package").and_then(|p| p.get("workspace")).and_then(toml::Value::as_str) {
        let path = joined_unless_rooted(dir, root).join("Cargo.toml");
        return Ok(held_or_why(&path, at.fs)?.map(|_| path));
    }
    for path in dir.ancestors().skip(1).map(|dir| dir.join("Cargo.toml")) {
        let table = held_or_why(&path, at.fs)?.and_then(|text| text.parse::<toml::Table>().ok());
        if table.is_some_and(|t| t.contains_key("workspace")) {
            return Ok(Some(path));
        }
    }
    Ok(None)
}
