//! `size_text`: a byte count as `cctao state` prints it.

const KIB: u128 = 1024;
const MIB: u128 = 1024 * 1024;

/// Below 1024 `<n> B`; below 1 MiB `<n> KB`, the bytes / 1024 rounded half up; else `<x.y> MiB` to one decimal,
/// rounded half up. Integer arithmetic, in u128 so no u64 overflows.
pub(crate) fn size_text(bytes: u64) -> String {
    let bytes = u128::from(bytes);
    if bytes < KIB {
        return format!("{bytes} B");
    }
    if bytes < MIB {
        return format!("{} KB", (bytes + KIB / 2) / KIB);
    }
    let tenths = (bytes * 10 + MIB / 2) / MIB;
    format!("{}.{} MiB", tenths / 10, tenths % 10)
}
