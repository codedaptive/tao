//! `StateFacts`: what `cctao state` found under the home folder, as plain data for `state_text` and `state_json`.
//! The types beside it are its parts; they are data only, with no behaviour, so they share its file and its tests
//! (state_text_tests.rs, state_json_tests.rs).

use crate::home_files::StateBound;
use std::path::PathBuf;

/// The facts `cctao state` prints: the variable that names the home folder (`home_var`, for the no-home line), the
/// bound `cctao check` keeps to, and what is kept under the home folder (`kept`, None when there is no home folder).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StateFacts {
    pub home_var: &'static str,
    pub bound: StateBound,
    pub kept: Option<KeptFacts>,
}

/// What a look at one file or folder found: not there, there but refused or unreadable (with why), or its facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Seen<T> {
    Missing,
    NotRead(String),
    Read(T),
}

/// A file or folder's path and what a look at it found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Entry<T> {
    pub path: PathBuf,
    pub seen: Seen<T>,
}

/// Everything under one home folder: the state folder (its facts are only whether it is there), whether `cctao check`
/// records, the config file (`NotRead` carries why it is ignored), the savings log, the telemetry folder and its
/// files (one per repository, by name), the sessions folder and the install record (its size).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct KeptFacts {
    pub folder: Entry<()>,
    pub recording: bool,
    pub config: Entry<()>,
    pub savings: Entry<LogFacts>,
    pub telemetry: Entry<Vec<Entry<LogFacts>>>,
    pub sessions: Entry<KeysFacts>,
    pub installed: Entry<u64>,
}

/// A log file: its size, its line count, the size of its older file `<name>.1`, and its last line's `time` and
/// `folder` (None when the file has no line or its last line does not carry both).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LogFacts {
    pub bytes: u64,
    pub lines: u64,
    pub older: Seen<u64>,
    pub last: Option<LastLine>,
}

/// The two fields `cctao state` reads from a log's last line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LastLine {
    pub time: String,
    pub folder: String,
}

/// The sessions folder's keys files: how many, their bytes in all, and the oldest one's modified time in seconds since
/// the epoch (None when there is none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct KeysFacts {
    pub files: u64,
    pub bytes: u64,
    pub oldest: Option<u64>,
}
