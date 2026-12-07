//! `StateBound`: how much `cctao check` keeps in the state folder under the home folder.

/// The bound on the state folder: each log file (`savings.jsonl`, each `telemetry/<root>.jsonl`) is rotated to
/// `<name>.1` before a line would take it past `log_bytes`; a session's keys file is started anew before its keys
/// would take it past `keys_bytes`; and a check that writes a keys file removes each other keys file unchanged for
/// more than `keys_idle_secs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateBound {
    /// The most bytes a log file holds.
    pub log_bytes: u64,
    /// The most bytes a session's keys file holds.
    pub keys_bytes: u64,
    /// Seconds a keys file may stay unchanged before another session's check removes it.
    pub keys_idle_secs: u64,
}

impl StateBound {
    /// 16 MiB per log file, 16 MiB per keys file, keys files unchanged for 30 days removed.
    pub const DEFAULT: StateBound =
        StateBound { log_bytes: 16 * 1024 * 1024, keys_bytes: 16 * 1024 * 1024, keys_idle_secs: 30 * 24 * 60 * 60 };
}
