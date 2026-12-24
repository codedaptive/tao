//! The swift-package adapter: the layer direction read from SwiftPM's own answer for each Package.swift. Its entry
//! (`SWIFT_PACKAGE`) and the flow it runs for one rule (`run_swift_package`), the Swift version `swift --version`
//! names (`swift_version`), and whether a file is a manifest (`is_swift_manifest`).

mod is_swift_manifest;
mod run_swift_package;
mod swift_package_entry;
mod swift_version;

#[cfg(test)]
mod is_swift_manifest_tests;
#[cfg(test)]
mod run_swift_package_tests;
#[cfg(test)]
mod swift_package_entry_tests;
#[cfg(test)]
mod swift_version_tests;

pub use is_swift_manifest::is_swift_manifest;
pub(crate) use run_swift_package::run_swift_package;
pub use swift_package_entry::SWIFT_PACKAGE;
pub use swift_version::swift_version;
