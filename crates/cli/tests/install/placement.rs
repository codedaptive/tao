// codechi:test zit
use crate::support::{binary, executable, Fixture, EXE_BYTES};
use cli::InstallArgs;
use std::fs;

#[test]
fn places_executable_with_source_bytes() {
    let f = Fixture::new();
    assert_eq!(f.install(&InstallArgs::default()).0, 0);
    let binary = binary(&f.host.home);
    let placed = fs::symlink_metadata(&binary).unwrap();
    assert!(placed.file_type().is_file());
    assert_eq!(fs::read(&binary).unwrap(), EXE_BYTES);
    // A copy, not the source under a second name: the source's new bytes do not reach the placed file.
    fs::write(&f.host.exe, b"changed source").unwrap();
    assert_eq!(fs::read(&binary).unwrap(), EXE_BYTES);
    // Unix exec bit: install sets one on unix; Windows starts a program by its extension.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_ne!(placed.permissions().mode() & 0o100, 0);
    }
}

#[test]
fn foreign_file_at_binary_path_is_kept() {
    let f = Fixture::new();
    let binary = binary(&f.host.home);
    fs::create_dir_all(binary.parent().unwrap()).unwrap();
    fs::write(&binary, b"user's cctao").unwrap();
    let (status, out, _) = f.install(&InstallArgs::default());
    assert_eq!(status, 0);
    assert_eq!(fs::read(&binary).unwrap(), b"user's cctao");
    assert!(out.lines().any(|line| line.starts_with("kept ") && line.contains(binary.to_str().unwrap())), "{out}");
    assert_eq!(f.uninstall().0, 0);
    assert_eq!(fs::read(&binary).unwrap(), b"user's cctao");
}

#[test]
fn failed_reinstall_cleans_up_the_temporary_file() {
    let f = Fixture::new();
    let binary = binary(&f.host.home);
    let bin = binary.parent().unwrap();
    assert_eq!(f.install(&InstallArgs::default()).0, 0);
    fs::remove_file(&binary).unwrap();
    fs::create_dir(&binary).unwrap();

    assert_eq!(f.install(&InstallArgs::default()).0, 1);
    assert!(fs::symlink_metadata(&binary).unwrap().file_type().is_dir());
    assert_eq!(fs::read_dir(&binary).unwrap().count(), 0);
    assert!(fs::read_dir(bin).unwrap().all(|entry| {
        !entry.unwrap().file_name().to_string_lossy().ends_with(".installing")
    }));
}

// Symbolic link: Windows makes one only in Developer Mode or with admin rights.
#[cfg(unix)]
#[test]
fn a_symlink_at_the_old_temp_name_is_not_followed() {
    let f = Fixture::new();
    let bin = f.host.home.join(".local").join("bin");
    fs::create_dir_all(&bin).unwrap();
    let victim = f.root.join("victim");
    fs::write(&victim, b"victim").unwrap();
    let temp = bin.join(".cctao.installing");
    std::os::unix::fs::symlink(&victim, &temp).unwrap();
    assert_eq!(f.install(&InstallArgs::default()).0, 0);
    assert_eq!(fs::read(&victim).unwrap(), b"victim");
    assert!(fs::symlink_metadata(&temp).unwrap().file_type().is_symlink());
    assert_eq!(fs::read_link(&temp).unwrap(), victim);
    assert_eq!(fs::read(bin.join("cctao")).unwrap(), EXE_BYTES);
}

// Symbolic link: Windows makes one only in Developer Mode or with admin rights.
#[cfg(unix)]
#[test]
fn a_symlink_at_the_first_temp_name_is_not_followed_and_install_moves_on() {
    let f = Fixture::new();
    let bin = f.host.home.join(".local").join("bin");
    fs::create_dir_all(&bin).unwrap();
    let victim = f.root.join("victim");
    fs::write(&victim, b"victim").unwrap();
    let temp = bin.join(format!(".cctao.{}.0.installing", std::process::id()));
    std::os::unix::fs::symlink(&victim, &temp).unwrap();

    assert_eq!(f.install(&InstallArgs::default()).0, 0);
    assert_eq!(fs::read(&victim).unwrap(), b"victim");
    assert!(fs::symlink_metadata(&temp).unwrap().file_type().is_symlink());
    assert_eq!(fs::read_link(&temp).unwrap(), victim);
    let binary = bin.join("cctao");
    assert!(fs::symlink_metadata(&binary).unwrap().file_type().is_file());
    assert_eq!(fs::read(&binary).unwrap(), EXE_BYTES);
}

#[cfg(unix)]
#[test]
fn a_home_alias_resolving_to_the_running_binary_takes_the_placed_spelling() {
    let f = Fixture::new();
    let placed = f.host.home.join(".local/bin/cctao");
    executable(&placed, EXE_BYTES);
    let alias = f.root.join("home-alias");
    std::os::unix::fs::symlink(&f.host.home, &alias).unwrap();
    let other = fs::canonicalize(&f.host.exe).unwrap();

    for (exe, expected) in [
        (fs::canonicalize(&placed).unwrap(), alias.join(".local/bin/cctao")),
        (other.clone(), other),
    ] {
        let host = cli::InstallHost::real(Some(alias.clone()), f.host.path_var.clone(), Ok(exe), &f.root, false).unwrap();
        assert_eq!(host.exe, expected);
    }
}

#[test]
fn default_install_places_only_cctao() {
    let f = Fixture::new();
    assert_eq!(f.install(&InstallArgs::default()).0, 0);
    let bin = f.host.home.join(".local").join("bin");
    let mut names = fs::read_dir(&bin).unwrap().map(|entry| entry.unwrap().file_name()).collect::<Vec<_>>();
    names.sort();
    let name = if cfg!(windows) { "cctao.exe" } else { "cctao" };
    assert_eq!(names, [name]);
    assert!(fs::symlink_metadata(bin.join(name)).unwrap().file_type().is_file());
}

#[test]
fn package_prefix_skips_placement() {
    let mut f = Fixture::new();
    let prefix = f.root.join("prefix");
    f.host.exe = prefix.join("bin").join("cctao");
    executable(&f.host.exe, EXE_BYTES);
    f.host.prefixes = vec![prefix];
    assert_eq!(f.install(&InstallArgs::default()).0, 0);
    assert!(!f.host.home.join(".local").join("bin").exists());
}

#[test]
fn no_place_skips_placement() {
    let f = Fixture::new();
    let args = InstallArgs { no_place: true, ..Default::default() };
    assert_eq!(f.install(&args).0, 0);
    assert!(!f.host.home.join(".local").join("bin").exists());
}
