use super::{answered, build_index_cmd, describe_package_cmd, manifest_walk, package_root, periphery_cmd, ScratchDir};
use crate::check_run::check_run;
use crate::entry::Entry;
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::repo_top::repo_top;
use crate::types::{Hit, Stop};
use rules::Rule;
use std::path::Path;

pub(crate) fn run_periphery(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let top = repo_top(folder, host.ports)?;
    let root = package_root(folder, &top).ok_or_else(|| Stop::NotAvailable {
        why: "no Package.swift at or above the rule file's folder: Periphery builds the project, and cctao runs it only on a Swift package".into(),
    })?;
    let scratch = ScratchDir::new().map_err(|err| Stop::Failed {
        code: None,
        stderr: format!("cannot make a scratch folder for Periphery: {err}"),
    })?;
    manifest_walk(&root, &top, &scratch.path, host)?;
    let build = scratch.path.join("build");
    let manifest = scratch.path.join("describe.json");
    written(&manifest, &answered(&describe_package_cmd(&root, &build), host)?.stdout)?;
    answered(&build_index_cmd(&root, &build), host)?;
    let store = build.join("out");
    if !store.is_dir() {
        return Err(Stop::Failed { code: None, stderr: format!("the build left no index store at {}", store.display()) });
    }
    let config = scratch.path.join("periphery.yml");
    written(&config, b"")?;
    let out = check_run(&periphery_cmd(&root, &store, &manifest, &config), host, rule)?;
    (entry.read)(&out, &rule.check, &root, folder).map_err(|err| parse_failed(&out, err))
}

fn written(path: &Path, bytes: &[u8]) -> Result<(), Stop> {
    std::fs::write(path, bytes)
        .map_err(|err| Stop::Failed { code: None, stderr: format!("cannot write {}: {err}", path.display()) })
}
