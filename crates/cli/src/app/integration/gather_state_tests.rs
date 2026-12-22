// codechi:test zit
use super::home::Home;
use crate::{app::gather_state::gather_state, output::Seen};
use std::fs;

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
    let facts = gather_state(Some(&home.0), &files);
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
    let state = gather_state(Some(&home.0), &host::Disk).kept.unwrap();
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
    let state = gather_state(Some(&home.0), &host::Disk).kept.unwrap();
    assert!(matches!(state.sessions.seen, Seen::Read(k) if (k.files, k.oldest) == (2, Some(1000))));
}

#[test]
fn unreadable_and_filtered_entries() {
    let home = Home::new();
    let gather = || gather_state(Some(&home.0), &host::Disk).kept.unwrap();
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
