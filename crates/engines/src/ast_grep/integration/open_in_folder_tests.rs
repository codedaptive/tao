// codechi:test rit
//! ZIT for opening ast-grep rules without following a symlink (on Windows, a symbolic link or a junction). A folder
//! link is `link_folder`'s: a symlink on Unix, a junction on Windows.

use super::super::open_in_folder;
use crate::integration::link_folder::link_folder;
use std::fs;
use std::io::Read;
use std::path::PathBuf;
// Unix only: used by the FIFO test helper `make_fifo`; Windows has no FIFO in the file tree.
#[cfg(unix)]
use std::path::Path;

struct Tree {
    root: PathBuf,
    folder: PathBuf,
}

impl Tree {
    fn new(test: &str) -> Self {
        let root = std::env::temp_dir().join(format!("engines-zit-{}-open-in-folder-{test}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let root = fs::canonicalize(root).unwrap();
        let folder = root.join("rules");
        fs::create_dir(&folder).unwrap();
        Self { root, folder }
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

/// Following the link reads the outside file, so the error is the refusal of a link, not a failed open. On Windows a
/// file symlink needs the symlink privilege; the windows-latest runners run as an administrator, which holds it, so a
/// link that cannot be made fails the test rather than skipping it.
#[test]
fn symlinked_file_to_outside_is_refused() {
    let tree = Tree::new("symlinked-file");
    let link = tree.folder.join("names.yml");
    fs::write(tree.root.join("outside.yml"), "id: outside\n").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(tree.root.join("outside.yml"), &link).unwrap();
    #[cfg(windows)]
    std::os::windows::fs::symlink_file(tree.root.join("outside.yml"), &link)
        .expect("symlink_file: windows-latest runs as an administrator, which may make a file symlink");
    assert_eq!(fs::read_to_string(&link).unwrap(), "id: outside\n");
    // The swap after rule_yaml_path's check is nondeterministic, so open the swapped state directly.
    assert_eq!(
        open_in_folder(&tree.folder, &link, "names.yml").unwrap_err(),
        "ast-grep rule names.yml changed while it was opened"
    );
}

#[test]
fn folder_link_at_rule_file_is_refused() {
    let tree = Tree::new("folder-link-at-rule");
    fs::create_dir(tree.root.join("target")).unwrap();
    link_folder(&tree.root.join("target"), &tree.folder.join("rule.yml"));
    assert_eq!(
        open_in_folder(&tree.folder, &tree.folder.join("rule.yml"), "rule.yml").unwrap_err(),
        "ast-grep rule rule.yml changed while it was opened"
    );
}

#[test]
fn symlinked_subfolder_to_outside_is_refused() {
    let tree = Tree::new("symlinked-subfolder");
    fs::create_dir(tree.root.join("elsewhere")).unwrap();
    fs::write(tree.root.join("elsewhere/names.yml"), "id: elsewhere\n").unwrap();
    link_folder(&tree.root.join("elsewhere"), &tree.folder.join("sub"));
    assert_eq!(
        open_in_folder(&tree.folder, &tree.folder.join("sub/names.yml"), "sub/names.yml").unwrap_err(),
        "ast-grep rule sub/names.yml changed while it was opened"
    );
}

#[test]
fn plain_file_in_folder_is_opened() {
    let tree = Tree::new("plain-file");
    fs::write(tree.folder.join("names.yml"), "id: names\n").unwrap();
    let mut file = open_in_folder(&tree.folder, &tree.folder.join("names.yml"), "names.yml").unwrap();
    let mut text = String::new();
    file.read_to_string(&mut text).unwrap();
    assert_eq!(text, "id: names\n");
}

#[test]
fn file_in_real_subfolder_is_opened() {
    let tree = Tree::new("real-subfolder");
    fs::create_dir(tree.folder.join("sub")).unwrap();
    fs::write(tree.folder.join("sub/names.yml"), "id: nested\n").unwrap();
    let mut file = open_in_folder(&tree.folder, &tree.folder.join("sub/names.yml"), "sub/names.yml").unwrap();
    let mut text = String::new();
    file.read_to_string(&mut text).unwrap();
    assert_eq!(text, "id: nested\n");
}

#[test]
fn missing_file_reports_read_failure() {
    let tree = Tree::new("missing-file");
    let error = open_in_folder(&tree.folder, &tree.folder.join("missing.yml"), "missing.yml").unwrap_err();
    assert!(error.starts_with("cannot read ast-grep rule missing.yml: "), "{error}");
}

#[test]
fn ancestor_swapped_for_a_symlink_is_refused() {
    let tree = Tree::new("ancestor-swap");
    fs::create_dir_all(tree.root.join("a/rules")).unwrap();
    fs::write(tree.root.join("a/rules/names.yml"), "id: names\n").unwrap();
    let folder = fs::canonicalize(tree.root.join("a/rules")).unwrap();
    fs::rename(tree.root.join("a"), tree.root.join("b")).unwrap();
    link_folder(&tree.root.join("b"), &tree.root.join("a"));
    assert_eq!(
        open_in_folder(&folder, &folder.join("names.yml"), "names.yml").err().as_deref(),
        Some("ast-grep rule names.yml changed while it was opened")
    );
}

#[test]
fn folder_swapped_for_a_symlink_is_refused() {
    let tree = Tree::new("folder-swap");
    fs::write(tree.folder.join("names.yml"), "id: names\n").unwrap();
    let folder = fs::canonicalize(&tree.folder).unwrap();
    fs::rename(&folder, tree.root.join("real")).unwrap();
    link_folder(&tree.root.join("real"), &folder);
    assert_eq!(
        open_in_folder(&folder, &folder.join("names.yml"), "names.yml").err().as_deref(),
        Some("ast-grep rule names.yml changed while it was opened")
    );
}

// Unix only: it makes a FIFO with `mkfifo`; Windows has no FIFO in the file tree.
#[cfg(unix)]
fn make_fifo(path: &Path) {
    let mkfifo = procio::Cmd { args: vec![path.as_os_str().to_owned()], ..procio::Cmd::new("mkfifo") };
    let made = procio::run(&mkfifo).unwrap();
    assert_eq!(made.code, Some(0), "{}", String::from_utf8_lossy(&made.stderr));
}

// Unix only: Windows has no FIFO in the file tree.
#[cfg(unix)]
#[test]
fn fifo_held_open_is_refused() {
    let tree = Tree::new("fifo-held");
    let path = tree.folder.join("names.yml");
    make_fifo(&path);
    let _held = fs::OpenOptions::new().read(true).write(true).open(&path).unwrap();
    assert_eq!(
        open_in_folder(&tree.folder, &path, "names.yml").err().as_deref(),
        Some("ast-grep rule names.yml is not a regular file")
    );
}

/// A FIFO opened without O_NONBLOCK and with no writer blocks the open, so this test passes only when the walk
/// never blocks. Unix only: Windows has no FIFO in the file tree.
#[cfg(unix)]
#[test]
fn fifo_with_no_other_handle_is_refused_without_blocking() {
    let tree = Tree::new("fifo-unheld");
    let path = tree.folder.join("names.yml");
    make_fifo(&path);
    assert_eq!(
        open_in_folder(&tree.folder, &path, "names.yml").err().as_deref(),
        Some("ast-grep rule names.yml is not a regular file")
    );
}

// Unix only: it restores the mode bits taken away below; Windows has no file mode bits.
#[cfg(unix)]
struct RestorePermissions(PathBuf);

// Unix only: it restores the mode bits taken away below; Windows has no file mode bits.
#[cfg(unix)]
impl Drop for RestorePermissions {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

// Unix only: Windows has no file mode bits to take a folder's read permission away with.
#[cfg(unix)]
#[test]
fn unreadable_ancestor_is_failed_naming_it() {
    use std::os::unix::fs::PermissionsExt;
    let tree = Tree::new("unreadable-ancestor");
    let anc = tree.root.join("anc");
    fs::create_dir_all(anc.join("rules")).unwrap();
    fs::write(anc.join("rules/names.yml"), "id: names\n").unwrap();
    let folder = fs::canonicalize(anc.join("rules")).unwrap();
    let _restore = RestorePermissions(anc.clone());
    fs::set_permissions(&anc, fs::Permissions::from_mode(0o311)).unwrap();
    assert_eq!(
        open_in_folder(&folder, &folder.join("names.yml"), "names.yml").err(),
        Some(format!(
            "cannot read ast-grep rule names.yml: cannot open folder {}: Permission denied (os error 13)",
            anc.display()
        ))
    );
}

#[test]
fn a_rule_needs_real_directories_and_a_regular_leaf() {
    let tree = Tree::new("directory-cases");
    fs::create_dir(tree.folder.join("sub")).unwrap();
    fs::write(tree.folder.join("file"), "").unwrap();
    for (check, expected) in [
        (".", "ast-grep rule . is not a regular file"),
        ("sub", "ast-grep rule sub is not a regular file"),
        ("missing/a.yml", "cannot read ast-grep rule missing/a.yml: "),
        ("file/a.yml", "ast-grep rule file/a.yml changed while it was opened"),
    ] {
        let error = open_in_folder(&tree.folder, &tree.folder.join(check), check).unwrap_err();
        assert!(error.starts_with(expected), "{check}: {error}");
    }
}

#[cfg(windows)]
#[test]
fn an_exclusively_held_ancestor_is_named_on_windows() {
    use std::os::windows::fs::OpenOptionsExt;
    let tree = Tree::new("exclusive-ancestor");
    let _held = fs::OpenOptions::new().read(true).share_mode(0).custom_flags(0x0200_0000)
        .open(&tree.root).unwrap();
    let err = open_in_folder(&tree.folder, &tree.folder.join("names.yml"), "names.yml").unwrap_err();
    let prefix = format!("cannot read ast-grep rule names.yml: cannot open folder {}: ", tree.root.display());
    assert!(err.starts_with(&prefix), "{err}");
}
