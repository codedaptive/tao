// codechi:test zit
use crate::entry::TempDir;
use crate::ruff::settings_not_read;
use rules::{RelPath, RuleFile};
use std::path::Path;

#[path = "../../../tests/support/git.rs"]
mod git_support;

struct Repo(TempDir<'static>);

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0.path);
    }
}

#[test]
fn settings_not_read_lists_nested_settings_not_used_by_any_rule() {
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    #[cfg(unix)]
    use std::path::PathBuf;

    #[cfg(unix)]
    struct RestorePermissions(PathBuf);
    #[cfg(unix)]
    impl Drop for RestorePermissions {
        fn drop(&mut self) {
            std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o644)).unwrap();
        }
    }

    let mut failed = Vec::new();
    for (name, _unreadable, extra, expected) in [
        ("unused dotfile", false, Some((".ruff.toml", "select = ['B']")),
            vec![RelPath::new("sub/.ruff.toml"), RelPath::new("sub/ruff.toml")]),
        ("unused Ruff pyproject", false, Some(("pyproject.toml", "[tool.ruff.lint]\nselect = ['E']")),
            vec![RelPath::new("sub/pyproject.toml"), RelPath::new("sub/ruff.toml")]),
        ("discovered and rule config", false, None, vec![RelPath::new("sub/ruff.toml")]),
        (
            "invalid pyproject",
            false,
            Some(("pyproject.toml", "not = [valid")),
            vec![RelPath::new("sub/pyproject.toml"), RelPath::new("sub/ruff.toml")],
        ),
        #[cfg(unix)]
        (
            "unreadable pyproject",
            true,
            None,
            vec![RelPath::new("sub/ruff.toml"), RelPath::new("sub2/pyproject.toml")],
        ),
    ] {
        let row = std::panic::catch_unwind(|| {
            let repo = Repo(TempDir::write(&host::Disk, "settings-not-read", "ruff.toml", "[lint]\nselect = ['E']\n").unwrap());
            let root = &repo.0.path;
            git_support::git(root, &["init", "-q"], b"");
            for folder in ["sub", "sub2", "sub3", "cfg"] { std::fs::create_dir(root.join(folder)).unwrap(); }
            std::fs::write(root.join("sub/ruff.toml"), "[lint]\nselect = ['F']\n").unwrap();
            if let Some((file, text)) = extra {
                std::fs::write(root.join("sub").join(file), text).unwrap();
            }
            for folder in ["sub2", "sub3"] {
                std::fs::write(root.join(folder).join("pyproject.toml"), "[project]\nname = 'example'\n").unwrap();
            }
            std::fs::write(root.join("cfg/ruff.toml"), "[lint]\nselect = ['E']\n").unwrap();
            git_support::git(root, &["add", "ruff.toml", "sub/ruff.toml"], b"");
            #[cfg(unix)]
            let path = root.join("sub2/pyproject.toml");
            #[cfg(unix)]
            let _restore = _unreadable.then(|| RestorePermissions(path.clone()));
            #[cfg(unix)]
            if _unreadable {
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
                assert!(std::fs::read(&path).is_err(), "permissions did not hold; running as root cannot prove this test");
            }
            let file = RuleFile::parse(
                "version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E7'\nconfig = 'cfg/ruff.toml'\nfix = 'f'\n",
                Path::new("."),
            )
            .unwrap();
            assert_eq!(settings_not_read(&file, root, crate::disk_ports::disk_ports()).unwrap(), expected, "{name}");
        });
        if row.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[cfg(unix)]
#[test]
fn settings_not_read_ignores_nonfiles_and_names_links_to_files() {
    use std::os::unix::fs::symlink;

    let mut failed = Vec::new();
    for (name, expected) in [
        ("link to folder", vec![]),
        ("dangling ruff", vec![]),
        ("dangling pyproject", vec![]),
        ("valid symlink", vec![RelPath::new("sub/ruff.toml")]),
    ] {
        let row = std::panic::catch_unwind(|| {
            let repo = Repo(TempDir::write(&host::Disk, "settings-not-read-link", "ruff.toml", "[lint]\nselect = ['E']\n").unwrap());
            let root = &repo.0.path;
            git_support::git(root, &["init", "-q"], b"");
            for folder in ["sub", "sub2", "cfg"] { std::fs::create_dir(root.join(folder)).unwrap(); }
            std::fs::write(root.join("cfg/real.toml"), "[lint]\nselect = ['F']\n").unwrap();
            match name {
                "link to folder" => symlink("../cfg", root.join("sub/ruff.toml")).unwrap(),
                "dangling ruff" => symlink("../missing.toml", root.join("sub/ruff.toml")).unwrap(),
                "dangling pyproject" => symlink("../missing.toml", root.join("sub2/pyproject.toml")).unwrap(),
                "valid symlink" => symlink("../cfg/real.toml", root.join("sub/ruff.toml")).unwrap(),
                _ => unreachable!(),
            }
            git_support::git(root, &["add", "."], b"");
            let file = RuleFile::parse("version = 1\n", Path::new(".")).unwrap();
            assert_eq!(settings_not_read(&file, root, crate::disk_ports::disk_ports()).unwrap(), expected, "{name}");
        });
        if row.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn settings_not_read_reports_git_listing_failure() {
    let mut failed = Vec::new();
    for (name, broken_index) in [("not a git repository", false), ("broken index", true)] {
        let row = std::panic::catch_unwind(|| {
            let repo = Repo(TempDir::write(&host::Disk, "settings-not-git", "ruff.toml", "[lint]\nselect = ['E']\n").unwrap());
            let root = std::fs::canonicalize(&repo.0.path).unwrap();
            if broken_index {
                git_support::git(&root, &["init", "-q"], b"");
                std::fs::write(root.join(".git/index"), "broken").unwrap();
            }
            let file = RuleFile::parse("version = 1\n", Path::new(".")).unwrap();
            let error = settings_not_read(&file, &root, crate::disk_ports::disk_ports()).unwrap_err();
            let prefix = format!("git cannot list the files of {}", root.display());
            if broken_index {
                assert!(error.starts_with(&format!("{prefix}: ")), "{name}: {error}");
                assert!(error.contains("index file smaller than expected"), "{name}: {error}");
            } else {
                assert_eq!(error, prefix, "{name}");
            }
        });
        if row.is_err() { failed.push(name); } else { eprintln!("{name}: passed"); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
