//! The layer direction both layers engines (cargo-metadata, swift-package) share: their params read and checked
//! (`read_layers` into `LayersSpec`), a folder's layer (`layer_of`), one package as a tool answered for it
//! (`LayerPackage`), and the findings (`layer_hits`). Also the check refusal (`layers_refusal`) and the manifests a
//! rule reads (`manifests_in_scope`).

mod layer_hits;
mod layer_of;
mod layer_package;
mod layers_refusal;
mod layers_spec;
mod manifests_in_scope;
mod read_layers;

#[cfg(test)]
mod layer_hits_tests;
#[cfg(test)]
mod layer_of_tests;
#[cfg(test)]
mod layers_refusal_tests;
#[cfg(test)]
mod manifests_in_scope_tests;
#[cfg(test)]
mod read_layers_tests;

pub(crate) use layer_hits::layer_hits;
pub(crate) use layer_of::layer_of;
pub(crate) use layer_package::LayerPackage;
pub(crate) use layers_refusal::layers_refusal;
pub(crate) use layers_spec::LayersSpec;
pub(crate) use manifests_in_scope::manifests_in_scope;
pub(crate) use read_layers::read_layers;
