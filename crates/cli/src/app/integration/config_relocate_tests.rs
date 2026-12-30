// codechi:test zit
use super::home::Home;
use super::home_config_selection_tests::command;
use std::{fs, path::Path};

fn put(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

#[test]
fn relocate_preserves_bytes_and_installs_private_file() {
    let home = Home::new();
    let cwd = Home::new();
    let source = home.0.join(".config").join("cctao").join("config.toml");
    let target = home.0.join(".code-chi").join("cctao.toml");
    let bytes = b"# retain formatting\nsavings_line = false  # quiet\n\nstate = true\n";
    put(&source, bytes);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&source, fs::Permissions::from_mode(0o644)).unwrap();
    }
    let (code, out, err) = command(crate::Home::Absolute(home.0.clone()), &cwd.0, &["config", "relocate"]);
    assert_eq!((code, out, err), (0, format!("relocated {} to {}\n", source.display(), target.display()), String::new()));
    assert!(!source.exists());
    assert_eq!(fs::read(&target).unwrap(), bytes);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(target).unwrap().permissions().mode() & 0o777, 0o600);
    }
}

macro_rules! conflict_cases {
    ($(($name:ident, $source:expr, $dest:literal)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let home = Home::new();
            let cwd = Home::new();
            let source = home.0.join(".config").join("cctao").join("config.toml");
            let target = home.0.join(".code-chi").join("cctao.toml");
            let source_bytes: Option<&[u8]> = $source;
            if let Some(bytes) = source_bytes { put(&source, bytes); }
            put(&target, $dest);
            let (code, out, err) = command(crate::Home::Absolute(home.0.clone()), &cwd.0, &["config", "relocate"]);
            assert_eq!((code, out.as_str()), (2, ""));
            assert!(err.contains(target.to_str().unwrap()), "{err}");
            assert!(err.contains(source.to_str().unwrap()), "{err}");
            assert!(err.contains("is occupied"), "{err}");
            assert_eq!(fs::read(&target).unwrap(), $dest);
            assert_eq!(fs::read(&source).ok().as_deref(), source_bytes);
        }
    )+};
}
conflict_cases!(
    (relocate_different_destination, Some(b"state = false\n"), b"state = true\n"),
    (relocate_identical_destination, Some(b"state = true\n"), b"state = true\n"),
    (relocate_occupied_before_missing_source, None, b"state = true\n"),
);

#[test]
fn relocate_missing_source_is_an_error_without_creating_config() {
    let home = Home::new();
    let cwd = Home::new();
    let source = home.0.join(".config").join("cctao").join("config.toml");
    let target = home.0.join(".code-chi").join("cctao.toml");
    let (code, out, err) = command(crate::Home::Absolute(home.0.clone()), &cwd.0, &["config", "relocate"]);
    assert_eq!((code, out.as_str()), (2, ""));
    assert!(err.contains(source.to_str().unwrap()), "{err}");
    assert!(!target.exists());
    assert!(!source.exists());
}

macro_rules! argument_cases {
    ($(($name:ident, $arg:literal, $expected:literal)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let home = Home::new();
            let cwd = Home::new();
            let source = home.0.join(".config/cctao/config.toml");
            let target = home.0.join(".code-chi/cctao.toml");
            put(&source, b"state = false\n");
            let (code, out, err) = command(crate::Home::Absolute(home.0.clone()), &cwd.0, &["config", "relocate", $arg]);
            assert_eq!(code, $expected);
            if $expected == 0 { assert!(out.contains("relocate")); } else { assert!(!err.is_empty()); }
            assert_eq!(fs::read(&source).unwrap(), b"state = false\n");
            assert!(!target.exists());
        }
    )+};
}
argument_cases!(
    (relocate_long_help, "--help", 0),
    (relocate_short_help, "-h", 0),
    (relocate_rejects_json, "--json", 2),
    (relocate_rejects_operand, "extra", 2),
);

#[test]
fn relocate_requires_absolute_home() {
    let cwd = Home::new();
    for (home, reason, fix) in [
        (crate::Home::Unset, format!("{} is not set to an absolute folder", engines::HOME_VAR), format!("Set {} to your absolute home folder, then run cctao config relocate.", engines::HOME_VAR)),
        (crate::Home::NotAbsolute("relative".into()), format!("{} is not absolute (relative)", engines::HOME_VAR), format!("Set {} to an absolute folder, then run the command again.", engines::HOME_VAR)),
    ] {
        let (code, out, err) = command(home, &cwd.0, &["config", "relocate"]);
        assert_eq!((code, out.as_str()), (2, ""));
        assert!(err.contains(&reason), "{err}");
        assert!(err.contains(&fix), "{err}");
    }
    assert_eq!(fs::read_dir(&cwd.0).unwrap().count(), 0);
}

#[cfg(unix)]
#[test]
fn relocate_reports_source_retained_after_install() {
    use std::os::unix::fs::PermissionsExt;

    struct RestorePermissions<'a>(&'a Path, fs::Permissions);
    impl Drop for RestorePermissions<'_> {
        fn drop(&mut self) { fs::set_permissions(self.0, self.1.clone()).unwrap(); }
    }

    let home = Home::new();
    let cwd = Home::new();
    let source = home.0.join(".config/cctao/config.toml");
    let target = home.0.join(".code-chi/cctao.toml");
    let bytes = b"# retain formatting\nstate = false\n";
    put(&source, bytes);
    let folder = source.parent().unwrap();
    let restore = RestorePermissions(folder, fs::metadata(folder).unwrap().permissions());
    fs::set_permissions(folder, fs::Permissions::from_mode(0o555)).unwrap();
    let probe = folder.join("probe");
    if fs::write(&probe, b"probe").is_ok() {
        fs::remove_file(probe).unwrap();
        drop(restore);
        panic!("the folder's mode bits did not refuse a write (root?), so this case cannot run");
    }
    let (code, out, err) = command(crate::Home::Absolute(home.0.clone()), &cwd.0, &["config", "relocate"]);
    drop(restore);
    assert_eq!((code, out.as_str()), (2, ""));
    assert!(err.contains(&format!("{} is active; {} remains", target.display(), source.display())), "{err}");
    assert_eq!(fs::read(&target).unwrap(), bytes);
    assert_eq!(fs::read(&source).unwrap(), bytes);
}

#[cfg(any(unix, windows))]
mod entry_links {
    use super::{command, fs, Home};
    use std::{io::ErrorKind, path::Path};

    #[cfg(windows)]
    use super::put;
    #[cfg(windows)]
    use crate::home_files::integration::folder_link::folder_link;
    #[cfg(windows)]
    use std::os::windows::fs::MetadataExt;

    fn file_link(target: &Path, link: &Path) {
        #[cfg(unix)]
        std::os::unix::fs::symlink(target, link).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(target, link)
            .unwrap_or_else(|error| panic!("create file symlink; enable Developer Mode or run as administrator: {error}"));
    }

    fn absent(path: &Path) {
        assert_eq!(fs::symlink_metadata(path).unwrap_err().kind(), ErrorKind::NotFound, "{}", path.display());
    }

    #[cfg(windows)]
    fn reparse(path: &Path) {
        assert_ne!(fs::symlink_metadata(path).unwrap().file_attributes() & 0x400, 0, "{}", path.display());
    }

    #[test]
    fn relocate_dangling_destination_link_is_occupied() {
        let home = Home::new();
        let cwd = Home::new();
        let source = home.0.join(".config").join("cctao").join("config.toml");
        let target = home.0.join(".code-chi").join("cctao.toml");
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        let missing = home.0.join("missing");
        file_link(&missing, &target);
        let snapshot = fs::read_link(&target).unwrap();
        assert_eq!(snapshot.file_name(), missing.file_name());
        assert_eq!(fs::canonicalize(snapshot.parent().unwrap()).unwrap(), fs::canonicalize(missing.parent().unwrap()).unwrap());
        #[cfg(windows)]
        reparse(&target);
        let (code, out, err) = command(crate::Home::Absolute(home.0.clone()), &cwd.0, &["config", "relocate"]);
        assert_eq!((code, out.as_str()), (2, ""));
        assert!(err.contains(&format!("{} is occupied", target.display())), "{err}");
        #[cfg(windows)]
        reparse(&target);
        assert_eq!(fs::read_link(&target).unwrap(), snapshot);
        absent(&source);
        absent(&missing);
    }

    #[cfg(windows)]
    #[test]
    fn relocate_refuses_source_file_reparse_point() {
        let home = Home::new();
        let cwd = Home::new();
        let outside = Home::new();
        let source = home.0.join(".config").join("cctao").join("config.toml");
        let target = home.0.join(".code-chi").join("cctao.toml");
        let outside_file = outside.0.join("source.toml");
        let bytes = b"state = false\n";
        put(&outside_file, bytes);
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        file_link(&outside_file, &source);
        reparse(&source);
        let snapshot = fs::read_link(&source).unwrap();
        assert_eq!(fs::canonicalize(&source).unwrap(), fs::canonicalize(&outside_file).unwrap());
        assert_eq!(fs::read(&source).unwrap(), bytes);
        let (code, out, err) = command(crate::Home::Absolute(home.0.clone()), &cwd.0, &["config", "relocate"]);
        assert_eq!((code, out.as_str()), (2, ""));
        assert!(err.contains(&format!("{} is a reparse point", source.display())), "{err}");
        reparse(&source);
        assert_eq!(fs::read_link(&source).unwrap(), snapshot);
        assert_eq!(fs::read(&source).unwrap(), bytes);
        assert_eq!(fs::read(&outside_file).unwrap(), bytes);
        absent(&target);
        drop(home);
        assert_eq!(fs::read(&outside_file).unwrap(), bytes);
    }

    #[cfg(windows)]
    #[test]
    fn relocate_refuses_legacy_parent_junction() {
        let home = Home::new();
        let cwd = Home::new();
        let outside = Home::new();
        let link = home.0.join(".config");
        let source = link.join("cctao").join("config.toml");
        let outside_file = outside.0.join("cctao").join("config.toml");
        let target = home.0.join(".code-chi").join("cctao.toml");
        let bytes = b"state = false\n";
        put(&outside_file, bytes);
        folder_link(&outside.0, &link);
        reparse(&link);
        let snapshot = fs::read_link(&link).unwrap();
        assert_eq!(fs::read(&source).unwrap(), bytes);
        let (code, out, err) = command(crate::Home::Absolute(home.0.clone()), &cwd.0, &["config", "relocate"]);
        assert_eq!((code, out.as_str()), (2, ""));
        assert!(err.contains(&format!("{} is a reparse point", link.display())), "{err}");
        reparse(&link);
        assert_eq!(fs::read_link(&link).unwrap(), snapshot);
        assert_eq!(fs::read(&source).unwrap(), bytes);
        assert_eq!(fs::read(&outside_file).unwrap(), bytes);
        absent(&target);
        drop(home);
        assert_eq!(fs::read(&outside_file).unwrap(), bytes);
    }

    #[cfg(windows)]
    #[test]
    fn relocate_refuses_canonical_parent_junction() {
        let home = Home::new();
        let cwd = Home::new();
        let outside = Home::new();
        let source = home.0.join(".config/cctao/config.toml");
        let link = home.0.join(".code-chi");
        let target = link.join("cctao.toml");
        let marker = outside.0.join("marker");
        let bytes = b"state = false\n";
        put(&source, bytes);
        put(&marker, b"outside marker");
        folder_link(&outside.0, &link);
        reparse(&link);
        let snapshot = fs::read_link(&link).unwrap();
        assert_eq!(fs::read(link.join("marker")).unwrap(), b"outside marker");
        absent(&target);
        let (code, out, err) = command(crate::Home::Absolute(home.0.clone()), &cwd.0, &["config", "relocate"]);
        assert_eq!((code, out.as_str()), (2, ""));
        assert!(err.contains(&format!("{} is a reparse point", link.display())), "{err}");
        reparse(&link);
        assert_eq!(fs::read_link(&link).unwrap(), snapshot);
        assert_eq!(fs::read(&source).unwrap(), bytes);
        assert_eq!(fs::read(&marker).unwrap(), b"outside marker");
        absent(&target);
        drop(home);
        assert_eq!(fs::read(&marker).unwrap(), b"outside marker");
    }
}

#[cfg(unix)]
macro_rules! unsafe_link_cases {
    ($(($name:ident, $link:literal)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let home = Home::new();
            let cwd = Home::new();
            let outside = Home::new();
            let source = home.0.join(".config/cctao/config.toml");
            let target = home.0.join(".code-chi/cctao.toml");
            let link = home.0.join($link);
            if $link == ".config/cctao/config.toml" {
                put(&outside.0.join("source"), b"state = false\n");
                fs::create_dir_all(link.parent().unwrap()).unwrap();
                std::os::unix::fs::symlink(outside.0.join("source"), &link).unwrap();
            } else {
                if $link == ".code-chi" { put(&source, b"state = false\n"); }
                fs::create_dir_all(link.parent().unwrap()).unwrap();
                std::os::unix::fs::symlink(&outside.0, &link).unwrap();
            }
            let (code, out, err) = command(crate::Home::Absolute(home.0.clone()), &cwd.0, &["config", "relocate"]);
            assert_eq!((code, out.as_str()), (2, ""));
            assert!(err.contains(link.to_str().unwrap()), "{err}");
            assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
            assert!(!target.exists());
            if $link == ".code-chi" { assert_eq!(fs::read(source).unwrap(), b"state = false\n"); }
        }
    )+};
}
#[cfg(unix)]
unsafe_link_cases!(
    (relocate_refuses_source_link, ".config/cctao/config.toml"),
    (relocate_refuses_source_parent_link, ".config"),
    (relocate_refuses_destination_parent_link, ".code-chi"),
);
