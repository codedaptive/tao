//! `own_copy`: whether a head entry is copied into the base copy rather than linked.

/// True when the entry's last `/`-separated part is exactly `Cargo.lock`. clippy's cargo rewrites `Cargo.lock` when
/// the base's manifests resolve differently, so a link to the head's file (a symlink on unix, a hard link on Windows)
/// would have it write the head's file; that entry is copied into the base copy instead.
pub(crate) fn own_copy(entry: &str) -> bool {
    entry.rsplit('/').next() == Some("Cargo.lock")
}
