//! `fnv1a_64`: the FNV-1a 64-bit hash of some bytes, for the session store's run keys.
//!
//! A key written in one run is read back in a later one, so the hash must give the same value for the same bytes in
//! every run of every cctao release. cli has no hash crate, and std's `DefaultHasher` promises no stable output across
//! releases, so FNV-1a 64 is written here, with the constants rules' baseline-set digest uses.

/// The FNV-1a 64 offset basis.
const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
/// The FNV-1a 64 prime.
const PRIME: u64 = 0x0000_0100_0000_01b3;

/// The FNV-1a 64 hash of `bytes`: from the offset basis, each byte xored in and then multiplied by the prime.
pub(crate) fn fnv1a_64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(OFFSET, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(PRIME))
}
