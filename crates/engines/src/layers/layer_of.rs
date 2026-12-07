//! `layer_of`: the layer a folder sits in.

use super::LayersSpec;

/// The index in `spec.layers` of the layer holding `rel`, a folder relative to the rule file's folder, `/`-separated
/// ("" for that folder itself). Each `layers` item gives its own index and each `place` key its value's; one holds
/// `rel` when it is `rel` or a folder above it, compared by whole parts, so `libsx` is not under `libs`. The deepest
/// one holding `rel` wins, which lets a `place` key or a nested item override the folder around it; none holds it:
/// None. Two of them never have the same depth and both hold `rel`, since that would be one folder given twice, which
/// `read_layers` refuses.
pub(crate) fn layer_of(spec: &LayersSpec, rel: &str) -> Option<usize> {
    let items = spec.layers.iter().enumerate().map(|(at, folder)| (folder.as_str(), at));
    let keys = spec.place.iter().map(|(folder, at)| (folder.as_str(), *at));
    items
        .chain(keys)
        .filter(|(folder, _)| holds(folder, rel))
        .max_by_key(|(folder, _)| folder.split('/').count())
        .map(|(_, at)| at)
}

fn holds(folder: &str, rel: &str) -> bool {
    rel.strip_prefix(folder).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}
