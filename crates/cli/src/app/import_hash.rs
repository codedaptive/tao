//! `import_hash`: the hash the import record keeps of each file an import writes.

use super::fnv1a_64::fnv1a_64;

/// `fnv1a64:` and the FNV-1a 64 hash of `bytes` as 16 lowercase hex digits. A restore compares it with the file's
/// bytes then, so it must give the same text for the same bytes in every cctao release (`fnv1a_64`).
pub(crate) fn import_hash(bytes: &[u8]) -> String {
    format!("fnv1a64:{:016x}", fnv1a_64(bytes))
}
