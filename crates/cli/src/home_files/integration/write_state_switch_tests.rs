// codechi:test zit

use crate::home_files::{select_user_config, write_state_switch, ConfigSelection};
use crate::refusal_overrides::RefusalOverrides;
use rules::HomeSetting;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

struct Home(PathBuf);
impl Home {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!("cctao-write-switch-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn config(&self) -> PathBuf {
        self.0.join(".config/cctao/config.toml")
    }
    fn selection(&self) -> ConfigSelection {
        select_user_config(Some(&self.0)).unwrap()
    }
}
impl Drop for Home {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

#[test]
fn write_state_switch_refuses_folder_and_invalid_utf8() {
    for (name, folder) in [("folder", true), ("invalid UTF-8", false)] {
        let home = Home::new();
        let path = home.config();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        if folder {
            fs::create_dir(&path).unwrap();
            fs::write(path.join("kept"), b"unchanged").unwrap();
        } else {
            fs::write(&path, b"\xff").unwrap();
        }
        let (failed_path, _) = write_state_switch(&host::Disk, &home.0, &home.selection(),true, &RefusalOverrides::default()).unwrap_err();
        assert_eq!(failed_path, path, "{name}");
        if folder {
            assert!(path.is_dir(), "{name}");
            assert_eq!(fs::read(path.join("kept")).unwrap(), b"unchanged", "{name}");
        } else {
            assert_eq!(fs::read(path).unwrap(), b"\xff", "{name}");
        }
    }
}

#[cfg(unix)]
#[test]
fn write_state_switch_sets_new_mode_and_keeps_existing_mode() {
    use std::os::unix::fs::PermissionsExt;
    for (name, starting_mode, expected_mode) in [
        ("new config", None, 0o644),
        ("existing config", Some(0o600), 0o600),
        ("group-readable config", Some(0o640), 0o640),
        ("setuid config", Some(0o4600), 0o600),
    ] {
        let home = Home::new();
        let path = match starting_mode {
            Some(_) => home.config(),
            None => home.0.join(".code-chi/cctao.toml"),
        };
        if let Some(mode) = starting_mode {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, b"state = false\n").unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
            assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o7777, mode, "{name}");
        }
        assert_eq!(write_state_switch(&host::Disk, &home.0, &home.selection(),true, &RefusalOverrides::default()).unwrap(), path, "{name}");
        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, expected_mode, "{name}");
        assert_eq!(mode & 0o7000, 0, "{name}");
        assert_eq!(fs::read(&path).unwrap(), b"state = true\n", "{name}");
    }
}

#[cfg(unix)]
#[test]
fn write_state_switch_reports_temporary_write_failure_at_config_path() {
    use std::os::unix::fs::PermissionsExt;
    let home = Home::new();
    let path = home.config();
    let folder = path.parent().unwrap();
    fs::create_dir_all(folder).unwrap();
    fs::write(&path, b"state = false\n").unwrap();
    fs::set_permissions(folder, fs::Permissions::from_mode(0o555)).unwrap();
    let probe = folder.join("probe");
    if fs::write(&probe, b"probe").is_ok() {
        fs::remove_file(probe).unwrap();
        fs::set_permissions(folder, fs::Permissions::from_mode(0o755)).unwrap();
        panic!("the folder's mode bits did not refuse a write (root?), so this case cannot run");
    }
    let result = write_state_switch(&host::Disk, &home.0, &home.selection(),true, &RefusalOverrides::default());
    fs::set_permissions(folder, fs::Permissions::from_mode(0o755)).unwrap();
    let (failed_path, _) = result.unwrap_err();
    assert_eq!(failed_path, path);
    assert_eq!(fs::read(path).unwrap(), b"state = false\n");
}

macro_rules! folder_link_cases {
    ($(($name:ident, $linked:literal, $enabled:literal, $on:literal, $missing:literal)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let home = Home::new();
            let target = Home::new();
            let link = home.0.join($linked);
            fs::create_dir_all(link.parent().unwrap()).unwrap();
            let reached = target.0.join(match $linked {
                ".config" => "cctao/config.toml",
                ".code-chi" => "cctao.toml",
                _ => "config.toml",
            });
            if !$missing {
                fs::create_dir_all(reached.parent().unwrap()).unwrap();
                fs::write(&reached, if $on { "state = false # kept\nsavings_line = false\n" } else { "state = true # kept\nsavings_line = false\n" }).unwrap();
            }
            super::folder_link::folder_link(&target.0, &link);
            let mut overrides = RefusalOverrides::default();
            if $enabled { overrides.set(HomeSetting::ConfigThroughLink); }
            let result = write_state_switch(&host::Disk, &home.0, &home.selection(),$on, &overrides);
            if $enabled {
                assert_eq!(result.unwrap(), fs::canonicalize(&reached).unwrap());
                let expected = if $missing {
                    "state = false\n"
                } else if $on {
                    "state = true # kept\nsavings_line = false\n"
                } else {
                    "state = false # kept\nsavings_line = false\n"
                };
                assert_eq!(fs::read_to_string(&reached).unwrap(), expected);
            } else {
                let (failed, why) = result.unwrap_err();
                assert_eq!(failed, link);
                assert!(why.ends_with(" (override: config_through_link)"), "{why}");
                if $missing {
                    assert!(!reached.exists());
                } else {
                    assert_eq!(fs::read_to_string(&reached).unwrap(), "state = true # kept\nsavings_line = false\n");
                }
            }
            assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        }
    )+};
}

folder_link_cases!(
    (write_state_switch_config_folder_refused, ".config", false, false, false),
    (write_state_switch_cctao_folder_refused, ".config/cctao", false, false, false),
    (write_state_switch_config_folder_off, ".config", true, false, false),
    (write_state_switch_cctao_folder_on, ".config/cctao", true, true, false),
    (write_state_switch_code_chi_folder_refused, ".code-chi", false, false, true),
    (write_state_switch_code_chi_folder_missing_config, ".code-chi", true, false, true),
    (write_state_switch_code_chi_folder_on, ".code-chi", true, true, false),
);

#[cfg(unix)]
macro_rules! file_link_cases {
    ($(($name:ident, $entry:literal, $kind:literal, $enabled:literal, $on:literal, $readonly:literal)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let home = Home::new();
            let target_home = Home::new();
            let path = home.0.join($entry);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            let target = target_home.0.join("target");
            match $kind {
                "file" => fs::write(&target, if $on { "state = false # kept\nsavings_line = false\n" } else { "state = true # kept\nsavings_line = false\n" }).unwrap(),
                "folder" => fs::create_dir(&target).unwrap(),
                "missing" => (),
                _ => unreachable!(),
            }
            std::os::unix::fs::symlink(&target, &path).unwrap();
            use std::os::unix::fs::PermissionsExt;
            if $readonly { fs::set_permissions(path.parent().unwrap(), fs::Permissions::from_mode(0o555)).unwrap(); }
            let mut overrides = RefusalOverrides::default();
            if $enabled { overrides.set(HomeSetting::ConfigThroughLink); }
            let result = write_state_switch(&host::Disk, &home.0, &home.selection(),$on, &overrides);
            if $readonly { fs::set_permissions(path.parent().unwrap(), fs::Permissions::from_mode(0o755)).unwrap(); }
            if !$enabled {
                let (failed, why) = result.unwrap_err();
                assert_eq!(failed, path);
                assert_eq!(why, "is a symbolic link (override: config_through_link)");
                assert_eq!(fs::read_to_string(&target).unwrap(), "state = true # kept\nsavings_line = false\n");
            } else if $kind == "missing" || $kind == "folder" {
                let (failed, why) = result.unwrap_err();
                assert_eq!(failed, path);
                assert_eq!(why, if $kind == "missing" { "is a link that reaches nothing" } else { "is not a file" });
                if $kind == "missing" { assert!(!target.exists()); } else { assert!(target.is_dir()); }
            } else {
                assert_eq!(result.unwrap(), fs::canonicalize(&target).unwrap());
                assert_eq!(fs::read_to_string(&target).unwrap(), if $on {
                    "state = true # kept\nsavings_line = false\n"
                } else {
                    "state = false # kept\nsavings_line = false\n"
                });
            }
            assert!(fs::symlink_metadata(&path).unwrap().file_type().is_symlink());
            assert_eq!(fs::read_link(&path).unwrap(), target);
        }
    )+};
}

#[cfg(unix)]
file_link_cases!(
    (write_state_switch_file_link_refused, ".config/cctao/config.toml", "file", false, false, false),
    (write_state_switch_file_link_off, ".config/cctao/config.toml", "file", true, false, true),
    (write_state_switch_file_link_on, ".config/cctao/config.toml", "file", true, true, false),
    (write_state_switch_file_link_dangling, ".config/cctao/config.toml", "missing", true, false, false),
    (write_state_switch_file_link_to_folder, ".config/cctao/config.toml", "folder", true, false, false),
    (write_state_switch_code_chi_file_link_refused, ".code-chi/cctao.toml", "file", false, false, false),
    (write_state_switch_code_chi_file_link_on, ".code-chi/cctao.toml", "file", true, true, false),
);

macro_rules! wrong_kind_cases {
    ($(($name:ident, $entry:literal, $why:expr)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let home = Home::new();
            let path = home.0.join($entry);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            if $entry == ".config" { fs::write(&path, "keep").unwrap(); }
            else { fs::create_dir(&path).unwrap(); }
            let (failed, why) = write_state_switch(&host::Disk, &home.0, &home.selection(),false, &RefusalOverrides::default()).unwrap_err();
            assert_eq!(failed, path);
            let expected: fn(&std::path::Path) -> String = $why;
            assert_eq!(why, expected(&path));
        }
    )+};
}

wrong_kind_cases!(
    (write_state_switch_config_is_folder, ".config/cctao/config.toml", |_| "is not a file".to_string()),
    (write_state_switch_config_folder_is_file, ".config", |path| format!("{} is not where cctao writes under HOME", path.display())),
    (write_state_switch_code_chi_config_is_folder, ".code-chi/cctao.toml", |_| "is not a file".to_string()),
);

#[cfg(unix)]
#[test]
fn write_state_switch_cctao_folder_link_to_file() {
    let home = Home::new();
    let target = home.0.join("target");
    fs::write(&target, "keep").unwrap();
    let link = home.0.join(".config/cctao");
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let mut overrides = RefusalOverrides::default();
    overrides.set(HomeSetting::ConfigThroughLink);
    let (failed, why) = write_state_switch(&host::Disk, &home.0, &home.selection(),false, &overrides).unwrap_err();
    assert_eq!(failed, link);
    assert_eq!(why, "is not a folder");
    assert_eq!(fs::read_to_string(&target).unwrap(), "keep");
}

#[cfg(unix)]
#[test]
fn switched_refuses_only_a_config_swapped_after_the_look() {
    for (name, look_after_swap) in [("swapped after the look", false), ("looked after the swap", true)] {
        let home = Home::new();
        let path = home.config();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"state = false\n").unwrap();
        let before = if look_after_swap { None } else { Some(fs::symlink_metadata(&path).unwrap()) };
        let decoy = path.with_file_name("decoy.toml");
        fs::write(&decoy, b"state = false\n# decoy\n").unwrap();
        fs::rename(decoy, &path).unwrap();
        let looked = before.unwrap_or_else(|| fs::symlink_metadata(&path).unwrap());
        let result = crate::home_files::write_state_switch::switched(&path, &looked, true);
        if look_after_swap {
            assert_eq!(result.map(|(text, _)| text), Ok("state = true\n# decoy\n".to_string()), "{name}");
        } else {
            assert!(result.is_err(), "{name}: got {result:?}");
        }
    }
}
