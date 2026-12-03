//! `ListLengths`: the lengths of a report's lists that `Counts::of` carries into the counts.

/// The lengths of a report's lists other than its kept findings, one per count of the same name.
pub(crate) struct ListLengths {
    pub(crate) silenced: usize,
    pub(crate) not_available: usize,
    pub(crate) failed: usize,
    pub(crate) not_applicable: usize,
    pub(crate) covers_nothing: usize,
    pub(crate) expired: usize,
    pub(crate) unverified: usize,
}
