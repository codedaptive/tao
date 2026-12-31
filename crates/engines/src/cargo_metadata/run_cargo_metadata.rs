use super::{cargo_metadata_cmd, is_cargo_manifest, parse_cargo_metadata, CargoPackage};
use crate::entry::{param_why, Entry};
use crate::rule_params::rule_params;
use crate::host::Host;
use crate::layers::{layer_hits, manifests_in_scope, read_layers, LayerPackage};
use crate::parse_failed::parse_failed;
use crate::periphery::answered;
use crate::types::{Hit, Stop};
use rules::Rule;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub(crate) fn run_cargo_metadata(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = host.ports.files;
    let params = rule_params(rule);
    let spec = read_layers(&params).map_err(|err| Stop::Failed { code: None, stderr: param_why(entry.name, err) })?;
    let mut covered: HashSet<PathBuf> = HashSet::new();
    let mut packages: Vec<LayerPackage> = Vec::new();
    for rel in manifests_in_scope(rule, folder, is_cargo_manifest, host.ports)? {
        let manifest = files.resolve_file(&folder.join(&rel)).map_err(|err| Stop::Failed {
            code: None,
            stderr: format!("cannot read {}: {err}", rel.display()),
        })?;
        if covered.contains(&manifest) {
            continue;
        }
        let mut cmd = cargo_metadata_cmd(folder, Some(&manifest));
        let run = crate::worker_launch::worker_launch(host, entry.engine, &mut cmd);
        let out = answered(&cmd, &Host { run: &run, ..*host })?;
        let answer = parse_cargo_metadata(&out).map_err(|err| parse_failed(&out, err))?;
        packages.extend(answer.into_iter().filter_map(|package| canonical(package, files, &mut covered)));
        covered.insert(manifest);
    }
    Ok(layer_hits(&spec, folder, &packages))
}

fn canonical(package: CargoPackage, files: &dyn ports::Files, covered: &mut HashSet<PathBuf>) -> Option<LayerPackage> {
    let manifest = files.resolve_file(&package.manifest).unwrap_or(package.manifest);
    covered.insert(manifest.clone()).then(|| LayerPackage {
        manifest,
        deps: package.path_deps.into_iter().map(|dir| files.resolve_dir(&dir).unwrap_or(dir)).collect(),
    })
}
