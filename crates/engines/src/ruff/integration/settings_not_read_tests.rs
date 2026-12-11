use crate::entry::TempDir;
use crate::ruff::settings_not_read;
use rules::{RelPath, RuleFile};
use std::path::Path;

#[path = "../../../tests/support/git.rs"]
mod git_support;

struct Repo(TempDir);

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0.path);
    }
}

#[test]
fn settings_not_read_lists_nested_settings_not_used_by_any_rule() {
    for (name, expected) in [("discovered and rule config", vec![RelPath::new("sub/ruff.toml")])] {
        let repo = Repo(TempDir::write("settings-not-read", "ruff.toml", "[lint]\nselect = ['E']\n").unwrap());
        let root = &repo.0.path;
        git_support::git(root, &["init", "-q"], b"");
        for folder in ["sub", "sub2", "cfg"] { std::fs::create_dir(root.join(folder)).unwrap(); }
        std::fs::write(root.join("sub/ruff.toml"), "[lint]\nselect = ['F']\n").unwrap();
        std::fs::write(root.join("sub2/pyproject.toml"), "[project]\nname = 'example'\n").unwrap();
        std::fs::write(root.join("cfg/ruff.toml"), "[lint]\nselect = ['E']\n").unwrap();
        git_support::git(root, &["add", "ruff.toml", "sub/ruff.toml"], b"");
        let file = RuleFile::parse("version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E7'\nconfig = 'cfg/ruff.toml'\nfix = 'f'\n", Path::new(".")).unwrap();
        assert_eq!(settings_not_read(&file, root).unwrap(), expected, "{name}");
    }
}

#[test]
fn settings_not_read_reports_git_listing_failure() {
    let repo = Repo(TempDir::write("settings-not-git", "ruff.toml", "[lint]\nselect = ['E']\n").unwrap());
    let root = std::fs::canonicalize(&repo.0.path).unwrap();
    let file = RuleFile::parse("version = 1\n", Path::new(".")).unwrap();
    assert_eq!(settings_not_read(&file, &root).err(), Some(format!("git cannot list the files of {}", root.display())), "not a git repository");
}
