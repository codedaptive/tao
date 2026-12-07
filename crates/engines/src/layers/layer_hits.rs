//! `layer_hits`: the path dependencies that point up the layers.

use super::{layer_of, LayerPackage, LayersSpec};
use crate::rel_to_folder::rel_to_folder;
use crate::types::Hit;
use rules::RelPath;
use std::path::Path;

/// One hit for each path dependency of a package on a folder in a later layer than the package's, at the package's
/// manifest relative to `folder` (the rule file's folder, canonical), with no line or column: the tools' answers give
/// none. A package's folder is its manifest's folder. A package or dependency outside `folder`, or under no layer, is
/// neither checked nor checked against. Hits come in package order, then dependency order, each once. Pure: it
/// reads no disk, so the paths are taken as given.
pub(crate) fn layer_hits(spec: &LayersSpec, folder: &Path, packages: &[LayerPackage]) -> Vec<Hit> {
    let mut hits: Vec<Hit> = Vec::new();
    for hit in packages.iter().flat_map(|package| package_hits(spec, folder, package)) {
        if !hits.contains(&hit) {
            hits.push(hit);
        }
    }
    hits
}

fn package_hits(spec: &LayersSpec, folder: &Path, package: &LayerPackage) -> Vec<Hit> {
    let (Some(path), Some((from, from_at))) = (
        rel_to_folder(folder, folder, &package.manifest.to_string_lossy()),
        package.manifest.parent().and_then(|dir| placed(spec, folder, dir)),
    ) else {
        return Vec::new();
    };
    package
        .deps
        .iter()
        .filter_map(|dep| placed(spec, folder, dep))
        .filter(|(_, to_at)| *to_at > from_at)
        .map(|(to, to_at)| Hit {
            path: path.clone(),
            line: None,
            col: None,
            what: format!(
                "{} (layer {}) depends on {} (layer {}), a higher layer",
                from.as_str(),
                spec.layers[from_at],
                to.as_str(),
                spec.layers[to_at]
            ),
        })
        .collect()
}

/// `dir` relative to `folder`, with its layer; None when it is outside `folder` or under no layer.
fn placed(spec: &LayersSpec, folder: &Path, dir: &Path) -> Option<(RelPath, usize)> {
    let rel = rel_to_folder(folder, folder, &dir.to_string_lossy())?;
    let at = layer_of(spec, rel.as_str())?;
    Some((rel, at))
}
