// codechi:test zit
use super::home::Home;
use crate::app::gather_state::gather_state;
use crate::home_files::{read_user_config, select_user_config};
use crate::output::{Seen, StateFacts};
use crate::refusal_overrides::RefusalOverrides;
use std::fs;

fn gather_home(home: &Home, files: &dyn ports::Files, overrides: RefusalOverrides) -> StateFacts {
    let selection = select_user_config(Some(&home.0));
    let mut config = read_user_config(selection.as_ref());
    if let Ok(user) = &mut config {
        user.overrides = overrides;
    }
    gather_state(Some(&home.0), files, selection, config)
}

#[test]
fn listing_fails_not_read() {
    let home = Home::new();
    let state_dir = crate::InstallPaths::under(&home.0).state_dir;
    let (telemetry, sessions) = (state_dir.join("telemetry"), state_dir.join("sessions"));
    fs::create_dir_all(&telemetry).unwrap();
    fs::create_dir_all(&sessions).unwrap();
    let files = ports_fakes::FakeFiles::new()
        .with_unreadable_folder(&telemetry)
        .with_unreadable_folder(&sessions);
    let facts = gather_home(&home, &files, RefusalOverrides::default());
    let kept = facts.kept.as_ref().unwrap();
    assert!(matches!(&kept.telemetry.seen, Seen::NotRead(why) if why == "permission denied"));
    assert!(matches!(&kept.sessions.seen, Seen::NotRead(why) if why == "permission denied"));
    let text = crate::output::state_text(&facts);
    assert!(text.contains(&format!("telemetry: {} (not read: permission denied)", telemetry.display())));
    assert!(text.contains(&format!("session keys: {} (not read: permission denied)", sessions.display())));
}

#[cfg(unix)]
#[test]
fn conditions_directory_enumeration() {
    use std::os::unix::fs::PermissionsExt;
    let home = Home::new();
    let folder = home.0.join(".local/state/cctao/sessions");
    fs::create_dir_all(&folder).unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o300)).unwrap();
    let denied = fs::read_dir(&folder).is_err();
    let state = gather_home(&home, &host::Disk, RefusalOverrides::default()).kept.unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(matches!(state.sessions.seen, Seen::NotRead(_)), denied, "sessions enumeration");
}

#[cfg(unix)]
#[test]
fn conditions_unknown_modified() {
    use std::time::{Duration, UNIX_EPOCH};
    let home = Home::new();
    let folder = home.0.join(".local/state/cctao/sessions");
    fs::create_dir_all(&folder).unwrap();
    let valid = UNIX_EPOCH + Duration::from_secs(1000);
    let early = UNIX_EPOCH - Duration::from_secs(100);
    for (name, time) in [("known.keys", valid), ("unknown.keys", early)] {
        fs::File::create(folder.join(name)).unwrap().set_modified(time).unwrap();
    }
    let state = gather_home(&home, &host::Disk, RefusalOverrides::default()).kept.unwrap();
    assert!(matches!(state.sessions.seen, Seen::Read(k) if (k.files, k.oldest) == (2, Some(1000))));
}

#[test]
fn unreadable_and_filtered_entries() {
    let home = Home::new();
    let gather = || gather_home(&home, &host::Disk, RefusalOverrides::default()).kept.unwrap();
    let config = home.0.join(".config/cctao");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("config.toml"), "[").unwrap();
    let local = home.0.join(".local");
    fs::write(&local, "").unwrap();
    let state = gather();
    assert!(state.recording && matches!(state.config.seen, Seen::NotRead(_)), "bad config");
    assert!(matches!(&state.folder.seen, Seen::NotRead(why) if why.contains(".local")), "blocked");
    assert!(matches!(state.imports.seen, Seen::NotRead(_)), "blocked imports");
    fs::remove_file(local).unwrap();
    let root = state.folder.path;
    fs::create_dir_all(root.join("sessions/bad.keys")).unwrap();
    fs::create_dir(root.join("telemetry")).unwrap();
    for path in ["sessions/other", "telemetry/a.jsonl.1", "imports.jsonl"] {
        fs::write(root.join(path), "abc").unwrap();
    }
    let state = gather();
    assert!(matches!(state.telemetry.seen, Seen::Read(files) if files.is_empty()), "older log");
    assert!(matches!(state.sessions.seen, Seen::Read(k) if (k.files, k.bytes, k.oldest) == (0, 0, None)), "non-keys");
    assert!(matches!(state.imports.seen, Seen::Read(log) if (log.bytes, log.lines) == (3, 1)), "imports");
}

#[test]
fn gather_state_override_facts() {
    let home = Home::new();
    let mut active = RefusalOverrides::default();
    active.set(rules::HomeSetting::RecordsThroughLinks);
    active.set(rules::HomeSetting::ConfigThroughLink);
    for (name, overrides, expected) in [
        ("none", RefusalOverrides::default(), vec![]),
        ("name order", active, vec!["config_through_link".to_string(), "records_through_links".to_string()]),
    ] {
        let facts = gather_home(&home, &host::Disk, overrides);
        assert_eq!(facts.kept.unwrap().overrides, expected, "{name}");
    }
}

#[cfg(unix)]
#[test]
fn gather_state_file_links() {
    use std::os::unix::fs::symlink;
    for (name, relative, enabled, dangling, expected) in [
        ("savings refused", "savings.jsonl", false, false, "is a symbolic link (override: records_through_links)"),
        ("telemetry file refused", "telemetry/a.jsonl", false, false, "is a symbolic link (override: records_through_links)"),
        ("installed refused", "installed", false, false, "is a symbolic link (override: install_record_through_links)"),
        ("imports refused", "imports.jsonl", false, false, "is a symbolic link"),
        ("savings followed", "savings.jsonl", true, false, "read"),
        ("telemetry file followed", "telemetry/a.jsonl", true, false, "read"),
        ("installed followed", "installed", true, false, "read"),
        ("savings dangling", "savings.jsonl", true, true, "is a link that reaches nothing"),
    ] {
        let home = Home::new();
        let target = home.0.join("target");
        let path = home.0.join(".local/state/cctao").join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        if !dangling { fs::write(&target, "{\"time\":\"t\",\"folder\":\"f\"}\n").unwrap(); }
        symlink(&target, &path).unwrap();
        let mut overrides = RefusalOverrides::default();
        if enabled {
            overrides.set(rules::HomeSetting::RecordsThroughLinks);
            overrides.set(rules::HomeSetting::InstallRecordThroughLinks);
        }
        let state = gather_home(&home, &host::Disk, overrides).kept.unwrap();
        let observed = match relative {
            "savings.jsonl" => state.savings.seen.map_log_for_test(),
            "imports.jsonl" => state.imports.seen.map_log_for_test(),
            "telemetry/a.jsonl" => match state.telemetry.seen {
                Seen::Read(files) => files.into_iter().next().unwrap().seen.map_log_for_test(),
                other => panic!("{name}: {other:?}"),
            },
            _ => match state.installed.seen {
                Seen::Read(bytes) => { assert_eq!(bytes, 26, "{name}"); "read".to_string() },
                Seen::NotRead(why) => why,
                other => panic!("{name}: {other:?}"),
            },
        };
        assert_eq!(observed, expected, "{name}");
    }
}

#[test]
fn gather_state_folder_links() {
    use ports::Files;
    let link_why = if cfg!(windows) { "is a reparse point" } else { "is a symbolic link" };
    let mut failed = Vec::new();
    for (place, relative, child) in [
        ("local", ".local", "state/cctao/savings.jsonl"),
        ("state", ".local/state", "cctao/savings.jsonl"),
        ("cctao", ".local/state/cctao", "savings.jsonl"),
        ("telemetry", ".local/state/cctao/telemetry", "a.jsonl"),
        ("sessions", ".local/state/cctao/sessions", "a.keys"),
    ] {
        for (mode, records, install) in [
            ("none", false, false),
            ("only records", true, false),
            ("only install", false, true),
            ("both", true, true),
        ] {
            let name = format!("{place} / {mode}");
            let result = std::panic::catch_unwind(|| {
                let home = Home::new();
                let target = home.0.join("target");
                let child = target.join(child);
                fs::create_dir_all(child.parent().unwrap()).unwrap();
                fs::write(&child, "{\"time\":\"t\",\"folder\":\"f\"}\n").unwrap();
                if !matches!(place, "telemetry" | "sessions") {
                    fs::write(child.parent().unwrap().join("imports.jsonl"), "{\"time\":\"t\",\"folder\":\"f\"}\n").unwrap();
                    fs::write(child.parent().unwrap().join("installed"), "installed record").unwrap();
                }
                let link = home.0.join(std::path::Path::new(relative).components().collect::<std::path::PathBuf>());
                fs::create_dir_all(link.parent().unwrap()).unwrap();
                host::Disk.make_link(&target, &link).unwrap();
                let mut overrides = RefusalOverrides::default();
                if records { overrides.set(rules::HomeSetting::RecordsThroughLinks); }
                if install { overrides.set(rules::HomeSetting::InstallRecordThroughLinks); }
                let state = gather_home(&home, &host::Disk, overrides).kept.unwrap();
                if place == "telemetry" {
                    match state.telemetry.seen {
                        Seen::Read(files) if records => assert_eq!(files.into_iter().next().unwrap().seen.map_log_for_test(), "read", "{name}"),
                        Seen::NotRead(why) if !records => assert_eq!(why, format!("{link_why} (override: records_through_links)"), "{name}"),
                        other => panic!("{name}: {other:?}"),
                    }
                } else if place == "sessions" {
                    match state.sessions.seen {
                        Seen::Read(keys) if records => assert_eq!((keys.files, keys.bytes), (1, 26), "{name}"),
                        Seen::NotRead(why) if !records => assert_eq!(why, format!("{link_why} (override: records_through_links)"), "{name}"),
                        other => panic!("{name}: {other:?}"),
                    }
                } else {
                    let refused = format!("{} {link_why} (override: install_record_through_links)", link.display());
                    let records_why = format!("{link_why} (override: records_through_links)");
                    let expected = (!records).then(|| records_why.clone());
                    assert_eq!(match &state.telemetry.seen { Seen::NotRead(why) => Some(why.clone()), _ => None }, expected, "{name}: telemetry");
                    assert_eq!(match &state.sessions.seen { Seen::NotRead(why) => Some(why.clone()), _ => None }, expected, "{name}: sessions");
                    assert_eq!(state.savings.seen.map_log_for_test(), if records { "read".to_string() } else { records_why }, "{name}");
                    if records || install {
                        assert!(matches!(state.folder.seen, Seen::Read(())), "{name}");
                    } else {
                        assert!(matches!(state.folder.seen, Seen::NotRead(why) if why == refused), "{name}");
                    }
                    assert_eq!(state.imports.seen.map_log_for_test(), if install { "read" } else { &refused }, "{name}");
                    if install {
                        assert!(matches!(state.installed.seen, Seen::Read(16)), "{name}");
                    } else {
                        assert!(matches!(state.installed.seen, Seen::NotRead(why) if why == refused), "{name}");
                    }
                }
            });
            if result.is_err() { failed.push(name); }
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

trait LogObservation {
    fn map_log_for_test(self) -> String;
}

impl LogObservation for Seen<crate::output::LogFacts> {
    fn map_log_for_test(self) -> String {
        match self {
            Seen::Read(log) => {
                assert_eq!((log.bytes, log.lines), (26, 1));
                let last = log.last.unwrap();
                assert_eq!((last.time.as_str(), last.folder.as_str()), ("t", "f"));
                "read".to_string()
            }
            Seen::NotRead(why) => why,
            other => panic!("{other:?}"),
        }
    }
}
