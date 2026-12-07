//! `gather_state`: what `cctao state` finds under the home folder, from the disk.
//! It touches the disk, so it has no unit test; its zone integration test, on a temporary home folder, belongs in app/integration.

use crate::home_files::{config_path, read_under_home, read_user_config, StateBound, SESSIONS_FOLDERS};
use crate::metadata_refusal::metadata_refusal;
use crate::output::{Entry, KeptFacts, KeysFacts, LastLine, LogFacts, Seen, StateFacts};
use crate::InstallPaths;
use engines::HOME_VAR;
use std::fs::{self, Metadata};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// The folders of the telemetry files under the home folder.
const TELEMETRY_FOLDERS: [&str; 4] = [".local", "state", "cctao", "telemetry"];

/// The facts under `home`, `kept` None when there is no home folder (None or empty). It reads only sizes, line counts,
/// modified times, each log's last line's `time` and `folder`, and the config as `read_user_config` reads it (a link
/// followed); it creates and writes nothing and asks git nothing. Each state folder from the home folder down and each
/// file in them is looked at with `symlink_metadata` and refused as `metadata_refusal` refuses it, so no link there is
/// followed; a log is read as `read_under_home` reads it. Under a folder not there, or refused, all is shown as it is.
pub(crate) fn gather_state(home: Option<&Path>) -> StateFacts {
    let kept = home.filter(|home| !home.as_os_str().is_empty()).map(kept_facts);
    StateFacts { home_var: HOME_VAR, bound: StateBound::DEFAULT, kept }
}

fn kept_facts(home: &Path) -> KeptFacts {
    let paths = InstallPaths::under(home);
    let state = &SESSIONS_FOLDERS[..3];
    let folder = look_folders(home, state);
    let config = config_path(home);
    let user_config = read_user_config(Some(home));
    let config_seen = match &user_config {
        Err(why) => Seen::NotRead(why.clone()),
        Ok(_) if fs::metadata(&config).is_ok() => Seen::Read(()),
        Ok(_) => Seen::Missing,
    };
    let (savings, telemetry) = (paths.state_dir.join("savings.jsonl"), paths.state_dir.join("telemetry"));
    let sessions = paths.state_dir.join("sessions");
    KeptFacts {
        recording: user_config.map_or(true, |config| config.state),
        config: Entry { path: config, seen: config_seen },
        savings: Entry { seen: carry(folder.clone(), |()| log_facts(home, state, &savings)), path: savings },
        telemetry: Entry { seen: carry(folder.clone(), |()| telemetry_facts(home, &telemetry)), path: telemetry },
        sessions: Entry { seen: carry(folder.clone(), |()| keys_facts(&sessions)), path: sessions },
        installed: Entry {
            seen: carry(folder.clone(), |()| carry(look(&paths.record, false), |looked| Seen::Read(looked.len()))),
            path: paths.record,
        },
        folder: Entry { path: paths.state_dir, seen: folder },
    }
}

/// `then` of what was read; what was not there or refused, as it is.
fn carry<T, U>(seen: Seen<T>, then: impl FnOnce(T) -> Seen<U>) -> Seen<U> {
    match seen {
        Seen::Read(read) => then(read),
        Seen::Missing => Seen::Missing,
        Seen::NotRead(why) => Seen::NotRead(why),
    }
}

/// Each of `folders` in turn, from `home` down: the first not there or refused (named with its path), else read.
fn look_folders(home: &Path, folders: &[&str]) -> Seen<()> {
    let mut path = home.to_path_buf();
    for name in folders {
        path.push(name);
        match look(&path, true) {
            Seen::Read(_) => {}
            Seen::Missing => return Seen::Missing,
            Seen::NotRead(why) => return Seen::NotRead(format!("{} {why}", path.display())),
        }
    }
    Seen::Read(())
}

/// What `symlink_metadata` finds at `path`, refused as `metadata_refusal` refuses a folder or a file.
fn look(path: &Path, want_folder: bool) -> Seen<Metadata> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Seen::Missing,
        Err(e) => Seen::NotRead(e.to_string()),
        Ok(looked) => match metadata_refusal(&looked, want_folder) {
            Some(why) => Seen::NotRead(why.to_string()),
            None => Seen::Read(looked),
        },
    }
}

/// The paths in `folder`, itself looked at first; its parents are already looked at by `look_folders`.
fn listing(folder: &Path) -> Seen<Vec<PathBuf>> {
    carry(look(folder, true), |_| match fs::read_dir(folder) {
        Ok(entries) => Seen::Read(entries.filter_map(|entry| entry.ok().map(|entry| entry.path())).collect()),
        Err(e) => Seen::NotRead(e.to_string()),
    })
}

/// The log at `path`, in `folders` under `home`: its size, its lines and last line as `read_under_home` reads them,
/// and the size of `<name>.1` beside it.
fn log_facts(home: &Path, folders: &[&str], path: &Path) -> Seen<LogFacts> {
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

/// Each `<root>.jsonl` in the telemetry folder, by name.
fn telemetry_facts(home: &Path, folder: &Path) -> Seen<Vec<Entry<LogFacts>>> {
    carry(listing(folder), |mut paths| {
        paths.retain(|path| path.extension().is_some_and(|ext| ext == "jsonl"));
        paths.sort();
        let files = paths.into_iter().map(|path| Entry { seen: log_facts(home, &TELEMETRY_FOLDERS, &path), path });
        Seen::Read(files.collect())
    })
}

/// The `*.keys` files in the sessions folder that pass the look as a regular file: how many, their bytes, the oldest
/// modified time. A refused entry is not counted.
fn keys_facts(folder: &Path) -> Seen<KeysFacts> {
    carry(listing(folder), |paths| {
        let mut keys = KeysFacts { files: 0, bytes: 0, oldest: None };
        for path in paths.iter().filter(|path| path.extension().is_some_and(|ext| ext == "keys")) {
            if let Seen::Read(looked) = look(path, false) {
                keys.files += 1;
                keys.bytes += looked.len();
                let modified = looked.modified().ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok());
                keys.oldest = match (keys.oldest, modified.map(|age| age.as_secs())) {
                    (Some(oldest), Some(secs)) => Some(oldest.min(secs)),
                    (oldest, secs) => oldest.or(secs),
                };
            }
        }
        Seen::Read(keys)
    })
}
