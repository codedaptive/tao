//! `own_copy`: whether a head entry is copied into the base copy rather than linked.

/// True when the entry's last `/`-separated part is exactly `Cargo.lock`; the list is `Cargo.lock` alone. clippy's
/// cargo rewrites `Cargo.lock` when the base's manifests resolve differently, so a link to the head's file (a symlink
/// on unix, a hard link on Windows) would have it write the head's file; that entry is copied into the base copy
/// instead. cargo is the only engine in the table that rewrites an ignored file in place: `node_modules` and `vendor`
/// are read, not written; Periphery builds in a folder of its own; dart writes nothing in `.dart_tool` (the zone
/// integration test `dart_package_config_is_unchanged` in tests/dart.rs).
pub(crate) fn own_copy(entry: &str) -> bool {
    entry.rsplit('/').next() == Some("Cargo.lock")
}
