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

pub(crate) fn run_cargo_metadata(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let params = rule_params(entry, rule)?;
    let spec = read_layers(&params).map_err(|err| Stop::Failed { code: None, stderr: param_why(entry.name, err) })?;
    let mut covered: HashSet<PathBuf> = HashSet::new();
    let mut packages: Vec<LayerPackage> = Vec::new();
    for rel in manifests_in_scope(rule, folder, is_cargo_manifest, host.ports)? {
        let manifest = std::fs::canonicalize(folder.join(&rel)).map_err(|err| Stop::Failed {
            code: None,
            stderr: format!("cannot read {}: {err}", rel.display()),
        })?;
        if covered.contains(&manifest) {
            continue;
        }
        let out = answered(&cargo_metadata_cmd(folder, Some(&manifest)), host)?;
        let answer = parse_cargo_metadata(&out).map_err(|err| parse_failed(&out, err))?;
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

fn canonical(path: PathBuf) -> PathBuf {
    std::fs::canonicalize(&path).unwrap_or(path)
}
