//! The cargo-metadata adapter: the layer direction read from cargo's own answer for each Cargo.toml. Its entry
//! (`CARGO_METADATA`) and the flow it runs for one rule (`run_cargo_metadata`), its command (`cargo_metadata_cmd`), the
//! two readers of its JSON (each package's manifest alone, `workspace_manifests`; the packages with their ids,
//! default-member flags and path dependencies, `parse_cargo_metadata`, into `CargoPackage`), and whether a file is a
//! manifest (`is_cargo_manifest`).
//! The command is the crate's one `cargo metadata` run: clippy's conf check (`clippy_conf_free`) runs it too and reads
//! its answer through `workspace_manifests`.

mod cargo_inputs;
mod cargo_metadata_cmd;
mod cargo_metadata_entry;
mod cargo_metadata_reads;
mod cargo_package;
mod is_cargo_manifest;
mod parse_cargo_metadata;
mod run_cargo_metadata;
mod workspace_manifests;

#[cfg(test)]
mod cargo_inputs_tests;
#[cfg(test)]
mod cargo_metadata_cmd_tests;
#[cfg(test)]
mod cargo_metadata_entry_tests;
#[cfg(test)]
mod cargo_metadata_reads_tests;
#[cfg(test)]
mod is_cargo_manifest_tests;
#[cfg(test)]
mod parse_cargo_metadata_tests;
#[cfg(test)]
mod run_cargo_metadata_tests;
#[cfg(test)]
mod workspace_manifests_tests;

pub(crate) use cargo_inputs::cargo_inputs;
pub use cargo_metadata_cmd::cargo_metadata_cmd;
pub use cargo_metadata_entry::CARGO_METADATA;
pub(crate) use cargo_metadata_reads::cargo_metadata_reads;
pub use cargo_package::CargoPackage;
pub use is_cargo_manifest::is_cargo_manifest;
pub use parse_cargo_metadata::parse_cargo_metadata;
pub(crate) use run_cargo_metadata::run_cargo_metadata;
pub use workspace_manifests::workspace_manifests;
