use super::is_swift_manifest;
use crate::entry::{param_why, Entry};
use crate::rule_params::rule_params;
use crate::host::Host;
use crate::layers::{layer_hits, manifests_in_scope, read_layers, LayerPackage};
use crate::parse_failed::parse_failed;
use crate::periphery::{answered, dump_package_cmd, local_dependencies, ScratchDir};
use crate::types::{Hit, Stop};
use rules::Rule;
use std::path::Path;

pub(crate) fn run_swift_package(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = host.ports.files;
    let params = rule_params(rule);
    let spec = read_layers(&params).map_err(|err| Stop::Failed { code: None, stderr: param_why(entry.name, err) })?;
    let manifests = manifests_in_scope(rule, folder, is_swift_manifest, host.ports)?;
    let scratch = ScratchDir::new(host.ports.files).map_err(|err| Stop::Failed {
        code: None,
        stderr: format!("cannot make a scratch folder for swift-package: {err}"),
    })?;
    let build = scratch.path.join("build");
    let mut packages: Vec<LayerPackage> = Vec::new();
    for rel in manifests {
        let manifest = files.resolve_file(&folder.join(&rel)).map_err(|err| Stop::Failed {
            code: None,
            stderr: format!("cannot read {}: {err}", rel.display()),
        })?;
        let dir = manifest.parent().unwrap_or(folder);
        let mut cmd = dump_package_cmd(dir, &build);
        let run = crate::worker_launch::worker_launch(host, entry.engine, &mut cmd);
        let out = answered(&cmd, &Host { run: &run, ..*host })?;
        let deps = local_dependencies(&out).map_err(|err| parse_failed(&out, err))?;
        packages.push(LayerPackage {
            manifest,
            deps: deps.into_iter().map(|dir| files.resolve_dir(&dir).unwrap_or(dir)).collect(),
        });
    }
    Ok(layer_hits(&spec, folder, &packages))
}
