// codechi:test zit
//! ZIT for read_rule_yaml: the checked open across real files, parent paths and hard links.

use super::super::read_rule_yaml::read_rule_yaml;
use std::fs;
use std::path::PathBuf;

struct Tree {
    root: PathBuf,
    folder: PathBuf,
}

impl Tree {
    fn new(test: &str) -> Self {
        let root = std::env::temp_dir().join(format!("engines-zit-{}-read-rule-yaml-{test}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let root = fs::canonicalize(root).unwrap();
        let folder = root.join("rules");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("names.yml"), "id: names\n").unwrap();
        fs::write(root.join("outside.yml"), "id: outside\n").unwrap();
        Self { root, folder }
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

#[test]
fn file_in_subfolder_is_read_through_disk() {
    let tree = Tree::new("subfolder");
    fs::create_dir(tree.folder.join("sub")).unwrap();
    fs::write(tree.folder.join("sub/names.yml"), "id: nested\n").unwrap();
    assert_eq!(read_rule_yaml(&host::Disk, &tree.folder, "sub/names.yml"), Ok("id: nested\n".into()));
}

#[test]
fn a_linked_folder_on_the_walk_is_refused() {
    let tree = Tree::new("linked-folder");
    fs::create_dir(tree.folder.join("real")).unwrap();
    fs::write(tree.folder.join("real/names.yml"), "id: nested\n").unwrap();
    ports::Files::make_link(&host::Disk, &tree.folder.join("real"), &tree.folder.join("sub")).unwrap();
    assert_eq!(
        read_rule_yaml(&host::Disk, &tree.folder, "sub/names.yml"),
        Err("ast-grep rule sub/names.yml meets a link: cctao opens a rule YAML without following links".into())
    );
}

#[cfg(windows)]
#[test]
fn compressed_file_is_read_through_disk() {
    let tree = Tree::new("compressed");
    let text = "id: names\n".repeat(16384);
    fs::write(tree.folder.join("names.yml"), &text).unwrap();
    let output = procio::run(&procio::Cmd {
        args: ["/c", "/exe:lzx", "names.yml"].map(Into::into).to_vec(),
        cwd: Some(tree.folder.clone()),
        ..procio::Cmd::new("compact.exe")
    }, &host::SystemClock::default()).unwrap();
    assert_eq!(output.code, Some(0));
    assert_eq!(read_rule_yaml(&host::Disk, &tree.folder, "names.yml"), Ok(text));
}

#[test]
fn file_inside_folder_is_read() {
    let tree = Tree::new("inside");
    assert_eq!(read_rule_yaml(&host::Disk, &tree.folder, "names.yml"), Ok("id: names\n".to_string()));
}

#[test]
fn parent_file_outside_folder_is_refused() {
    let tree = Tree::new("parent-outside");
    assert_eq!(
        read_rule_yaml(&host::Disk, &tree.folder, "../outside.yml"),
        Err("ast-grep rule ../outside.yml is outside the rule file's folder".to_string())
    );
}

#[test]
fn hard_link_to_file_outside_folder_is_refused() {
    let tree = Tree::new("hard-link-outside");
    fs::hard_link(tree.root.join("outside.yml"), tree.folder.join("link.yml")).unwrap();
    assert_eq!(
        read_rule_yaml(&host::Disk, &tree.folder, "link.yml"),
        Err("ast-grep rule link.yml has more than one hard link: cctao reads a rule YAML only when its folder holds the only link".to_string())
    );
}

#[test]
fn missing_file_reports_read_failure() {
    let tree = Tree::new("missing");
    let err = read_rule_yaml(&host::Disk, &tree.folder, "missing.yml").unwrap_err();
    assert!(err.starts_with("cannot read ast-grep rule missing.yml"), "{err}");
}

#[test]
fn a_resolved_directory_cannot_open_as_a_rule() {
    let tree = Tree::new("directory");
    fs::create_dir(tree.folder.join("directory.yml")).unwrap();
    assert_eq!(read_rule_yaml(&host::Disk, &tree.folder, "directory.yml"),
        Err("ast-grep rule directory.yml is not a regular file".into()));
}
