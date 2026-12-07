//! `telemetry_bytes`: what the telemetry files take in all, for `cctao state`.

use super::state_facts::{Entry, LogFacts, Seen};

/// The sum of each file's bytes and its older file's (`<name>.1`); a file or older file not read adds 0.
pub(crate) fn telemetry_bytes(files: &[Entry<LogFacts>]) -> u64 {
    files
        .iter()
        .map(|file| match &file.seen {
            Seen::Read(log) => log.bytes + if let Seen::Read(older) = log.older { older } else { 0 },
            Seen::Missing | Seen::NotRead(_) => 0,
        })
        .sum()
}
