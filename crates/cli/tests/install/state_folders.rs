// codechi:test zit
use crate::support::{binary, snapshot, Fixture, RemovalHook};
use cli::{run_install, run_uninstall, InstallArgs};
use program_path::joined_parts;
use std::fs;

fn refused_folder(command: &str, folder: &str, record_below: Option<&str>, link: bool) {
    let f = Fixture::new();
    let blocked = joined_parts(&f.host.home, folder);
    fs::create_dir_all(blocked.parent().unwrap()).unwrap();
    let target = f.root.join("target");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("keep"), b"keep").unwrap();
    let victim = f.root.join("victim");
    fs::write(&victim, b"victim").unwrap();
    if link {
        if let Some(record_below) = record_below {
            let record = target.join(record_below);
            fs::create_dir_all(record.parent().unwrap()).unwrap();
            fs::write(record, format!("file {}\n", victim.display())).unwrap();
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(&target, &blocked).unwrap();
        #[cfg(windows)]
        crate::support::folder_link(&target, &blocked);
    } else {
        fs::write(&blocked, b"keep file").unwrap();
    }
    let home_before = snapshot(&f.host.home);
    let target_before = snapshot(&target);
    let (status, _, err) = match command {
        "install" => f.install(&InstallArgs::default()),
        "uninstall" => f.uninstall(),
        _ => unreachable!(),
    };
    let what = if !link {
        "is not a folder"
    } else if cfg!(windows) {
        "is a reparse point"
    } else {
        "is a symbolic link"
    };
    let ending = if link { " (override: install_record_through_links)" } else { "" };
    let why = format!(
        "cctao: cannot {command}: {} {what}, not a folder cctao keeps its install record under{ending}",
        blocked.display()
    );
    let next = if command == "install" {
        "next: Fix the cause above and run cctao install again; nothing was placed."
    } else {
        "next: Fix the cause above and run cctao uninstall again."
    };
    assert_eq!(status, 1, "{command} {folder}: {err}");
    assert!(err.lines().any(|line| line == why), "{command} {folder}: {err}");
    assert!(err.lines().any(|line| line == next), "{command} {folder}: {err}");
    assert_eq!(snapshot(&f.host.home), home_before, "{command} {folder}");
    assert_eq!(snapshot(&target), target_before, "{command} {folder}");
    assert_eq!(fs::read(&victim).unwrap(), b"victim", "{command} {folder}");
    assert!(!binary(&f.host.home).exists(), "{command} {folder}");
}

macro_rules! cases {
    ($( $(#[$attr:meta])* $name:ident: ($command:expr, $folder:expr, $record:expr, $link:expr); )*) => {
        $(
            $(#[$attr])*
            #[test]
            fn $name() {
                refused_folder($command, $folder, $record, $link);
            }
        )*
    };
}

cases! {
    #[cfg(unix)] install_local_link: ("install", ".local", Some("state/cctao/installed"), true);
    #[cfg(unix)] install_state_link: ("install", ".local/state", Some("cctao/installed"), true);
    #[cfg(unix)] install_cctao_link: ("install", ".local/state/cctao", Some("installed"), true);
    #[cfg(unix)] uninstall_local_link: ("uninstall", ".local", Some("state/cctao/installed"), true);
    #[cfg(unix)] uninstall_state_link: ("uninstall", ".local/state", Some("cctao/installed"), true);
    #[cfg(unix)] uninstall_cctao_link: ("uninstall", ".local/state/cctao", Some("installed"), true);
    #[cfg(unix)] uninstall_state_link_without_record: ("uninstall", ".local/state", None, true);
    install_state_file: ("install", ".local/state", None, false);
    uninstall_state_file: ("uninstall", ".local/state", None, false);
    #[cfg(windows)] install_state_junction: ("install", ".local/state", Some("cctao/installed"), true);
    #[cfg(windows)] uninstall_state_junction: ("uninstall", ".local/state", Some("cctao/installed"), true);
}

fn state_race(command: &str, link: bool, running: bool) {
    let mut f = Fixture::new();
    let binary = binary(&f.host.home);
    if command == "uninstall" {
        assert_eq!(f.install(&InstallArgs::default()).0, 0);
        if running {
            f.host.exe = binary.clone();
        }
    }
    let state = f.host.home.join(".local").join("state");
    let blocked = if link { state.clone() } else { state.join("cctao") };
    let target = f.root.join("target");
    fs::create_dir_all(target.join("cctao")).unwrap();
    fs::write(target.join("keep"), b"keep").unwrap();
    let victim = f.root.join("victim");
    fs::write(&victim, b"victim").unwrap();
    if command == "uninstall" {
        fs::write(target.join("cctao").join("installed"), b"target record").unwrap();
    }
    let before = snapshot(&target);
    let mut out = RemovalHook {
        trigger: format!("{} {}", if command == "install" { "placed" } else { "removed" }, binary.display()),
        pending: Vec::new(),
        action: || {
            fs::rename(&blocked, f.root.join("saved-state"))?;
            if link {
                #[cfg(unix)]
                std::os::unix::fs::symlink(&target, &blocked)?;
                #[cfg(windows)]
                crate::support::folder_link(&target, &blocked);
            } else {
                fs::create_dir(&blocked)?;
                if command == "uninstall" {
                    fs::write(blocked.join("installed"), b"replacement record")?;
                }
            }
            Ok(())
        },
        result: None,
    };
    let mut err = Vec::new();
    let status = if command == "install" {
        run_install(&InstallArgs::default(), &f.host, &host::Disk, &mut |_| panic!("unexpected picker"), &mut out, &mut err)
    } else {
        run_uninstall(&f.host, &ports_fakes::FakeClock::new(0), &host::Disk, &mut out, &mut err)
    };
    assert!(out.result.is_some(), "hook did not fire");
    assert!(matches!(out.result, Some(Ok(()))), "hook failed: {:?}", out.result);
    let err = String::from_utf8(err).unwrap();
    #[cfg(windows)]
    if command == "install" && !link {
        assert_eq!(status, 0, "{err}");
        assert!(blocked.join("installed").is_file());
        assert!(binary.is_file());
        return;
    }
    assert_eq!(status, 1, "{command}: {err}");
    let what = if !link {
        "changed while cctao was using it"
    } else if cfg!(windows) {
        "is a reparse point"
    } else {
        "is a symbolic link"
    };
    let ending = if link { " (override: install_record_through_links)" } else { "" };
    let why = format!(
        "cctao: cannot {command}: {} {what}, not a folder cctao keeps its install record under{ending}",
        blocked.display()
    );
    assert!(err.lines().any(|line| line == why), "{err}");
    let next = if command == "install" {
        "next: The install record was not written".to_string()
    } else if running {
        format!("next: Fix the cause above, then remove {} by hand", state.join("cctao").join("installed").display())
    } else {
        "next: Fix the cause above and run cctao uninstall again.".to_string()
    };
    assert!(err.lines().any(|line| line.starts_with(&next)), "{err}");
    assert_eq!(snapshot(&target), before);
    assert_eq!(fs::read(&victim).unwrap(), b"victim");
    if !link {
        let record = blocked.join("installed");
        if command == "install" {
            assert!(!record.exists());
        } else {
            assert_eq!(fs::read(record).unwrap(), b"replacement record");
        }
    }
}

macro_rules! state_race_cases {
    ($( $(#[$attr:meta])* $name:ident: ($command:expr, $link:expr, $running:expr); )*) => {
        $(
            $(#[$attr])*
            #[test]
            fn $name() {
                state_race($command, $link, $running);
            }
        )*
    };
}

state_race_cases! {
    state_race_install_link: ("install", true, false);
    #[cfg(unix)] state_race_install_other_folder: ("install", false, false);
    #[cfg(windows)] state_race_install_accepts_other_plain_folder: ("install", false, false);
    state_race_uninstall_running_link: ("uninstall", true, true);
    #[cfg(unix)] state_race_uninstall_running_other_folder: ("uninstall", false, true);
    state_race_uninstall_not_running_link: ("uninstall", true, false);
}

#[cfg(unix)]
#[test]
fn state_folder_metadata_denied_stops_install_before_placement() {
    let f = Fixture::new();
    let local = f.host.home.join(".local");
    fs::create_dir(&local).unwrap();
    let before = snapshot(&f.host.home);
    let (status, _, err) = crate::support::with_mode(&local, 0o000, || f.install(&InstallArgs::default()));
    assert_eq!(status, 1, "{err}");
    assert!(err.starts_with("cctao: cannot install: Permission denied"), "{err}");
    assert!(err.contains("next: Fix the cause above and run cctao install again; nothing was placed."), "{err}");
    assert_eq!(snapshot(&f.host.home), before);
}

fn install_record_override(f: &Fixture) {
    let config = f.host.home.join(".config/cctao/config.toml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(config, "[refusal_overrides]\ninstall_record_through_links = true\n").unwrap();
}

fn linked_state_round_trip(folder: &str, record_below: &str) {
    let f = Fixture::new();
    install_record_override(&f);
    let link = joined_parts(&f.host.home, folder);
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    let target = f.root.join("linked-state");
    fs::create_dir(&target).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, &link).unwrap();
    #[cfg(windows)]
    crate::support::folder_link(&target, &link);
    let (status, _, err) = f.install(&InstallArgs::default());
    assert_eq!(status, 0, "{folder}: {err}");
    assert!(target.join(record_below).is_file(), "{folder}");
    assert!(binary(&f.host.home).is_file(), "{folder}");
    let (status, _, err) = f.uninstall();
    assert_eq!(status, 0, "{folder}: {err}");
    assert!(!target.join(record_below).exists(), "{folder}");
    assert!(!binary(&f.host.home).exists(), "{folder}");
    assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "{folder}");
    assert_eq!(fs::canonicalize(&link).unwrap(), fs::canonicalize(&target).unwrap(), "{folder}");
}

macro_rules! linked_state_cases {
    ($($name:ident: ($folder:expr, $record:expr);)*) => {
        $(#[test] fn $name() { linked_state_round_trip($folder, $record); })*
    };
}

linked_state_cases! {
    override_local_link_round_trip: (".local", "state/cctao/installed");
    override_state_link_round_trip: (".local/state", "cctao/installed");
    override_cctao_link_round_trip: (".local/state/cctao", "installed");
}

#[cfg(unix)]
#[test]
fn override_state_link_to_missing_or_file_is_refused() {
    for (case, what) in [("missing", "is a link that reaches nothing"), ("file", "is not a folder")] {
        let f = Fixture::new();
        install_record_override(&f);
        let link = f.host.home.join(".local").join("state");
        fs::create_dir_all(link.parent().unwrap()).unwrap();
        let target = f.root.join("target");
        if case == "file" { fs::write(&target, b"keep").unwrap(); }
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let (status, _, err) = f.install(&InstallArgs::default());
        assert_eq!(status, 1, "{case}: {err}");
        let why = format!("cctao: cannot install: {} {what}, not a folder cctao keeps its install record under", link.display());
        assert!(err.lines().any(|line| line == why), "{case}: {err}");
        assert!(!binary(&f.host.home).exists(), "{case}");
        assert_eq!(fs::read_link(&link).unwrap(), target, "{case}");
    }
}

#[test]
fn uninstall_without_local_folder_succeeds() {
    let f = Fixture::new();
    let before = snapshot(&f.host.home);
    let (status, out, _) = f.uninstall();
    assert_eq!(status, 0);
    assert!(out.contains("nothing to remove"), "{out}");
    assert_eq!(snapshot(&f.host.home), before);
}
