use super::{Entry, LogFacts, Seen};

pub(crate) fn telemetry_bytes(files: &[Entry<LogFacts>]) -> u64 {
    files
        .iter()
        .map(|file| match &file.seen {
            Seen::Read(log) => log.bytes.saturating_add(if let Seen::Read(older) = log.older { older } else { 0 }),
            Seen::Missing | Seen::NotRead(_) => 0,
        })
        .fold(0, u64::saturating_add)
}
