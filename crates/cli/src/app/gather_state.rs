use super::carry::carry;
use super::file_error_why::file_error_why;
use super::gather_log_facts::log_facts;
use super::inspect_entry::inspect_entry;
use super::look::look;
use super::look_folders::look_folders;
use crate::home_files::{config_path, follow_file, read_user_config, StateBound, SESSIONS_FOLDERS};
use crate::output::{Entry, KeptFacts, KeysFacts, LogFacts, Seen, StateFacts};
use crate::refusal_overrides::RefusalOverrides;
use crate::InstallPaths;
use engines::HOME_VAR;
use rules::HomeSetting::{self, InstallRecordThroughLinks, RecordsThroughLinks};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const TELEMETRY_FOLDERS: [&str; 4] = [".local", "state", "cctao", "telemetry"];

pub(crate) fn gather_state(
    home: Option<&Path>,
    files: &dyn ports::Files,
    overrides: &Result<RefusalOverrides, String>,
) -> StateFacts {
    let kept = home.filter(|home| !home.as_os_str().is_empty()).map(|home| kept_facts(home, files, overrides));
    StateFacts { home_var: HOME_VAR, bound: StateBound::DEFAULT, kept }
}

fn kept_facts(home: &Path, files: &dyn ports::Files, overrides: &Result<RefusalOverrides, String>) -> KeptFacts {
    let paths = InstallPaths::under(home);
    let state = &SESSIONS_FOLDERS[..3];
    let records = overrides.as_ref().is_ok_and(|o| o.has(RecordsThroughLinks));
    let install = overrides.as_ref().is_ok_and(|o| o.has(InstallRecordThroughLinks));
    let installed = look_folders(home, state, install, Some(InstallRecordThroughLinks));
    let folder = if records && !install { look_folders(home, state, true, None) } else { installed.clone() };
    let logs = if records { folder.clone() } else { look_folders(home, state, false, Some(RecordsThroughLinks)) };
    let config = config_path(home);
    let user_config = read_user_config(Some(home));
    let config_seen = match &user_config {
        Err(why) => Seen::NotRead(why.clone()),
        Ok(_) if fs::metadata(&config).is_ok() => Seen::Read(()),
        Ok(_) => Seen::Missing,
    };
    let telemetry = paths.state_dir.join("telemetry");
    let imports = paths.state_dir.join("imports.jsonl");
    KeptFacts {
        recording: user_config.map_or(true, |config| config.state),
        config: Entry { path: config, seen: config_seen },
        overrides: overrides.as_ref().map(|o| o.in_force().into_iter().map(String::from).collect()).map_err(Clone::clone),
        savings: Entry {
            seen: carry(logs.clone(), |dir| record_log(home, state, &dir.join("savings.jsonl"), records)),
            path: paths.state_dir.join("savings.jsonl"),
        },
        telemetry: Entry {
            seen: carry(logs.clone(), |dir| telemetry_facts(home, &dir, &telemetry, files, records)),
            path: telemetry,
        },
        sessions: Entry {
            seen: carry(logs, |dir| keys_facts(&dir, files, records)),
            path: paths.state_dir.join("sessions"),
        },
        installed: Entry {
            seen: carry(installed.clone(), |dir| {
                carry(record_file(&dir.join("installed"), InstallRecordThroughLinks, install), |(_, m)| Seen::Read(m.len()))
            }),
            path: paths.record,
        },
        imports: Entry {
            seen: carry(installed, |dir| {
                if install { log_facts(&dir, &[], &dir.join("imports.jsonl")) } else { log_facts(home, state, &imports) }
            }),
            path: imports,
        },
        folder: Entry { path: paths.state_dir, seen: carry(folder, |_| Seen::Read(())) },
    }
}

fn record_file(path: &Path, setting: HomeSetting, follow: bool) -> Seen<(PathBuf, fs::Metadata)> {
    if follow {
        return match follow_file(path) {
            Ok(target) => carry(look(&target, false), |m| Seen::Read((target, m))),
            Err(why) => Seen::NotRead(why),
        };
    }
    match inspect_entry(path, false) {
        Ok(seen) => carry(seen, |m| Seen::Read((path.to_owned(), m))),
        Err(why) => Seen::NotRead(why.with_setting(setting)),
    }
}

fn record_log(home: &Path, folders: &[&str], path: &Path, follow: bool) -> Seen<LogFacts> {
    carry(record_file(path, RecordsThroughLinks, follow), |(target, _)| {
        if follow { log_facts(target.parent().unwrap_or(home), &[], &target) } else { log_facts(home, folders, path) }
    })
}

fn listing(dir: &Path, name: &str, files: &dyn ports::Files, follow: bool) -> Seen<Vec<PathBuf>> {
    carry(look_folders(dir, &[name], follow, Some(RecordsThroughLinks)), |folder| match files.list(&folder) {
        Ok(entries) => Seen::Read(entries.into_iter().map(|entry| folder.join(entry.name)).collect()),
        Err(e) => Seen::NotRead(file_error_why(&e)),
    })
}

fn telemetry_facts(home: &Path, dir: &Path, shown: &Path, files: &dyn ports::Files, follow: bool) -> Seen<Vec<Entry<LogFacts>>> {
    carry(listing(dir, "telemetry", files, follow), |mut paths| {
        paths.retain(|path| path.extension().is_some_and(|ext| ext == "jsonl"));
        paths.sort();
        Seen::Read(paths.into_iter().map(|path| Entry {
            seen: record_log(home, &TELEMETRY_FOLDERS, &path, follow),
            path: shown.join(path.file_name().unwrap_or_default()),
        }).collect())
    })
}

fn keys_facts(dir: &Path, files: &dyn ports::Files, follow: bool) -> Seen<KeysFacts> {
    carry(listing(dir, "sessions", files, follow), |paths| {
        let mut keys = KeysFacts { files: 0, bytes: 0, oldest: None };
        for path in paths.iter().filter(|path| path.extension().is_some_and(|ext| ext == "keys")) {
            if let Seen::Read((_, looked)) = record_file(path, RecordsThroughLinks, follow) {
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
