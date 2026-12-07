//! `KeysFacts`: the facts `cctao state` reports for the sessions folder's keys files. Data only, with no behaviour;
//! covered by state_text_tests.rs and state_json_tests.rs.

/// The sessions folder's keys files: how many, their bytes in all, and the oldest one's modified time in seconds since
/// the epoch (None when there is none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct KeysFacts {
    pub files: u64,
    pub bytes: u64,
    pub oldest: Option<u64>,
}
