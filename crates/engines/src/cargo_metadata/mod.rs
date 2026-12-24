mod cargo_metadata_cmd;
mod cargo_metadata_entry;
mod cargo_metadata_reads;
mod cargo_package;
mod is_cargo_manifest;
mod parse_cargo_metadata;
mod run_cargo_metadata;
mod workspace_manifests;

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

pub use cargo_metadata_cmd::cargo_metadata_cmd;
pub use cargo_metadata_entry::CARGO_METADATA;
pub(crate) use cargo_metadata_reads::cargo_metadata_reads;
pub use cargo_package::CargoPackage;
pub use is_cargo_manifest::is_cargo_manifest;
pub use parse_cargo_metadata::parse_cargo_metadata;
pub(crate) use run_cargo_metadata::run_cargo_metadata;
pub use workspace_manifests::workspace_manifests;
