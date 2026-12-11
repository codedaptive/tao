//! `log_facts`: what `cctao state` finds for one log file under the home folder, from the disk.
//! It touches the disk, so it has no unit test; gather_state's integration test, on a temporary home folder, covers it.

use super::carry::carry;
use super::look::look;
use crate::home_files::read_under_home;
use crate::output::{LastLine, LogFacts, Seen};
use std::path::Path;

/// The log at `path`, in `folders` under `home`: its size, its lines and last line as `read_under_home` reads them,
/// and the size of `<name>.1` beside it.
pub(super) fn log_facts(home: &Path, folders: &[&str], path: &Path) -> Seen<LogFacts> {
    carry(look(path, false), |looked| {
        let name = path.file_name().map_or(String::new(), |name| name.to_string_lossy().into_owned());
        let Some(text) = read_under_home(Some(home), folders, &name) else {
            return Seen::NotRead("cannot be read as UTF-8 text".to_string());
        };
        let mut older = path.as_os_str().to_owned();
        older.push(".1");
        Seen::Read(LogFacts {
            bytes: looked.len(),
            lines: u64::try_from(text.lines().count()).unwrap_or(u64::MAX),
            older: carry(look(Path::new(&older), false), |older| Seen::Read(older.len())),
            last: last_line(&text),
        })
    })
}

/// The `time` and `folder` of the last line that is not blank, when it is a JSON object carrying both as strings.
fn last_line(text: &str) -> Option<LastLine> {
    let line: serde_json::Value = serde_json::from_str(text.lines().rev().find(|line| !line.trim().is_empty())?).ok()?;
    Some(LastLine { time: line.get("time")?.as_str()?.to_string(), folder: line.get("folder")?.as_str()?.to_string() })
}
