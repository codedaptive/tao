//! `gather_state`: what `cctao state` finds under the home folder, from the disk: the state folder, the config, the
//! savings log, the telemetry files, the session keys, the install record and the import record.
//! It touches the disk, so it has no unit test; its integration test, on a temporary home folder, belongs in app/integration.

use super::carry::carry;
use super::gather_log_facts::log_facts;
use super::look::look;
use crate::home_files::{config_path, read_user_config, StateBound, SESSIONS_FOLDERS};
use crate::output::{Entry, KeptFacts, KeysFacts, LogFacts, Seen, StateFacts};
use crate::InstallPaths;
use engines::HOME_VAR;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// The folders of the telemetry files under the home folder.
const TELEMETRY_FOLDERS: [&str; 4] = [".local", "state", "cctao", "telemetry"];

/// The facts under `home`, `kept` None when there is no home folder (None or empty). It reads only sizes, line counts,
/// modified times, the last line's `time` and `folder` of each log and of the import record, and the config as `read_user_config` reads it (a link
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
    let (sessions, imports) = (paths.state_dir.join("sessions"), paths.state_dir.join("imports.jsonl"));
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
        imports: Entry { seen: carry(folder.clone(), |()| log_facts(home, state, &imports)), path: imports },
        folder: Entry { path: paths.state_dir, seen: folder },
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

/// The paths in `folder`, itself looked at first; its parents are already looked at by `look_folders`.
fn listing(folder: &Path) -> Seen<Vec<PathBuf>> {
    carry(look(folder, true), |_| match fs::read_dir(folder) {
        Ok(entries) => Seen::Read(entries.filter_map(|entry| entry.ok().map(|entry| entry.path())).collect()),
        Err(e) => Seen::NotRead(e.to_string()),
    })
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
