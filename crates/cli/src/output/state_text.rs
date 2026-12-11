//! `state_text`: what `cctao state` prints as text.

use super::size_text::size_text;
use super::{Entry, KeptFacts, KeysFacts, LogFacts, Seen, StateFacts};
use super::telemetry_bytes::telemetry_bytes;
use crate::home_files::utc_rfc3339;
use std::fmt::Write;

const SAVINGS_LINE: &str = "  each line: time, folder, verb, output and baseline tokens, session";
const TELEMETRY_LINE: &str = "  each line: time, version, folder, head, base, base mode, kind, paths, exit, engines, \
                              and each rule's state with its findings' path, line and message";
const KEYS_LINE: &str = "  each line: a rule, its engine, and hashes of the files its run read";
const IMPORTS_LINE: &str = "  each line: time, folder, the rule file, the ruff settings file renamed or cut, the cut tables' \
                            bytes and offsets, each written file's hash; or the import a restore closed";
const MIB: u64 = 1024 * 1024;
const DAY_SECS: u64 = 24 * 60 * 60;

/// The text, each line ending in a newline. With no home folder, the one line `state folder: none (no <home_var>
/// set): cctao keeps nothing`. Else, in this order: the state folder, recording and how to switch it, the config, the
/// savings log, the telemetry folder and one line per file, the session keys, the install record, the import record
/// (its facts as the savings log's), and the bound. A
/// file or folder not there says `(none)` after its path (a config, `(missing: defaults)`), a refused one `(not read:
/// <why>)`, a config that does not parse `(ignored: <why>)`.
pub(crate) fn state_text(facts: &StateFacts) -> String {
    let Some(kept) = &facts.kept else {
        return format!("state folder: none (no {} set): cctao keeps nothing\n", facts.home_var);
    };
    let mut text = String::new();
    // Writing to a String cannot fail.
    let _ = write_kept(&mut text, kept);
    let _ = writeln!(
        text,
        "bound: each log {} MiB, one older file kept; keys files unchanged for {} days removed",
        facts.bound.log_bytes / MIB,
        facts.bound.keys_idle_secs / DAY_SECS
    );
    text
}

fn write_kept(text: &mut String, kept: &KeptFacts) -> std::fmt::Result {
    writeln!(text, "state folder: {}", head(&kept.folder, |_| String::new()))?;
    if kept.recording {
        writeln!(text, "recording: on (turn off: cctao state off)")?;
    } else {
        writeln!(text, "recording: off (turn on: cctao state on)")?;
    }
    let config = match &kept.config.seen {
        Seen::Missing => " (missing: defaults)".to_string(),
        Seen::NotRead(why) => format!(" (ignored: {why})"),
        Seen::Read(()) => String::new(),
    };
    writeln!(text, "config: {}{config}", kept.config.path.display())?;
    writeln!(text, "savings log: {}", head(&kept.savings, savings_facts))?;
    writeln!(text, "{SAVINGS_LINE}")?;
    writeln!(text, "telemetry: {}", head(&kept.telemetry, |files| telemetry_facts(files)))?;
    if let Seen::Read(files) = &kept.telemetry.seen {
        for file in files {
            writeln!(text, "  {}", telemetry_file(file))?;
        }
    }
    writeln!(text, "{TELEMETRY_LINE}")?;
    writeln!(text, "session keys: {}", head(&kept.sessions, keys_facts))?;
    writeln!(text, "{KEYS_LINE}")?;
    writeln!(text, "install record: {}", head(&kept.installed, |_| String::new()))?;
    writeln!(text, "import record: {}", head(&kept.imports, savings_facts))?;
    writeln!(text, "{IMPORTS_LINE}")
}

/// `<path>` then ` (none)`, ` (not read: <why>)`, or what `facts` gives for what was read.
fn head<T>(entry: &Entry<T>, facts: impl Fn(&T) -> String) -> String {
    let path = entry.path.display();
    match &entry.seen {
        Seen::Missing => format!("{path} (none)"),
        Seen::NotRead(why) => format!("{path} (not read: {why})"),
        Seen::Read(read) => format!("{path}{}", facts(read)),
    }
}

/// `, <lines> lines, <size>[, older <size>][, last <time>]`.
fn savings_facts(log: &LogFacts) -> String {
    let older = match &log.older {
        Seen::Missing => String::new(),
        Seen::NotRead(why) => format!(", older (not read: {why})"),
        Seen::Read(bytes) => format!(", older {}", size_text(*bytes)),
    };
    let last = log.last.as_ref().map_or(String::new(), |last| format!(", last {}", last.time));
    format!(", {} lines, {}{older}{last}", log.lines, size_text(log.bytes))
}

/// `, <n> repositories, <size> in all`, the size being `telemetry_bytes`.
fn telemetry_facts(files: &[Entry<LogFacts>]) -> String {
    format!(", {} repositories, {} in all", files.len(), size_text(telemetry_bytes(files)))
}

/// `<root id>  <lines> lines, <size>[, last <time>  <folder>]`, or `<root id>  (not read: <why>)`.
fn telemetry_file(file: &Entry<LogFacts>) -> String {
    let root = file.path.file_stem().map_or(String::new(), |stem| stem.to_string_lossy().into_owned());
    match &file.seen {
        Seen::Missing => format!("{root}  (none)"),
        Seen::NotRead(why) => format!("{root}  (not read: {why})"),
        Seen::Read(log) => {
            let last = log.last.as_ref().map_or(String::new(), |last| format!(", last {}  {}", last.time, last.folder));
            format!("{root}  {} lines, {}{last}", log.lines, size_text(log.bytes))
        }
    }
}

/// `, <n> files, <size> in all[, oldest <YYYY-MM-DD>]`.
fn keys_facts(keys: &KeysFacts) -> String {
    let oldest = keys.oldest.map_or(String::new(), |secs| {
        format!(", oldest {}", utc_rfc3339(secs).split('T').next().unwrap_or(""))
    });
    format!(", {} files, {} in all{oldest}", keys.files, size_text(keys.bytes))
}
