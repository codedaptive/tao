// codechi:test zit

use super::super::rule_yaml_path::rule_yaml_path;
use std::fs;
use std::path::{Path, PathBuf};

struct Tree {
    root: PathBuf,
    folder: PathBuf,
}

impl Tree {
    fn new(test: &str) -> Self {
        let root = std::env::temp_dir().join(format!("engines-zit-{}-rule-yaml-path-{test}", std::process::id()));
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
fn file_inside_folder_resolves_to_canonical_path() {
    let tree = Tree::new("inside");
    assert_eq!(rule_yaml_path(&host::Disk, &tree.folder, "names.yml", &[]), Ok((tree.folder.clone(), fs::canonicalize(tree.folder.join("names.yml")).unwrap())));
}

#[test]
fn subdirectory_parent_component_can_resolve_inside_folder() {
    let tree = Tree::new("sub-parent");
    fs::create_dir(tree.folder.join("sub")).unwrap();
    assert_eq!(rule_yaml_path(&host::Disk, &tree.folder, "sub/../names.yml", &[]), Ok((tree.folder.clone(), fs::canonicalize(tree.folder.join("names.yml")).unwrap())));
}

#[test]
fn parent_file_outside_folder_is_refused() {
    let tree = Tree::new("parent-outside");
    assert_eq!(rule_yaml_path(&host::Disk, &tree.folder, "../outside.yml", &[]), Err("ast-grep rule ../outside.yml is outside the rule file's folder (override: ast_grep_rule_outside_folder)".to_string()));
}

#[cfg(unix)]
#[test]
fn symlink_to_file_outside_folder_is_refused() {
    let tree = Tree::new("symlink-outside");
    std::os::unix::fs::symlink(tree.root.join("outside.yml"), tree.folder.join("link.yml")).unwrap();
    assert_eq!(rule_yaml_path(&host::Disk, &tree.folder, "link.yml", &[]), Err("ast-grep rule link.yml meets a link: cctao opens a rule YAML without following links (override: ast_grep_rule_through_links)".to_string()));
}

#[cfg(unix)]
#[test]
fn symlinked_subfolder_to_outside_is_refused() {
    let tree = Tree::new("symlinked-subfolder-outside");
    fs::create_dir(tree.root.join("elsewhere")).unwrap();
    fs::write(tree.root.join("elsewhere/names.yml"), "id: names\n").unwrap();
    std::os::unix::fs::symlink(tree.root.join("elsewhere"), tree.folder.join("sub")).unwrap();
    assert_eq!(rule_yaml_path(&host::Disk, &tree.folder, "sub/names.yml", &[]), Err("ast-grep rule sub/names.yml meets a link: cctao opens a rule YAML without following links (override: ast_grep_rule_through_links)".to_string()));
}

#[cfg(unix)]
#[test]
fn symlink_to_file_inside_folder_is_refused() {
    let tree = Tree::new("symlink-inside");
    std::os::unix::fs::symlink(tree.folder.join("names.yml"), tree.folder.join("link.yml")).unwrap();
    assert_eq!(rule_yaml_path(&host::Disk, &tree.folder, "link.yml", &[]), Err("ast-grep rule link.yml meets a link: cctao opens a rule YAML without following links (override: ast_grep_rule_through_links)".to_string()));
}

#[test]
fn linked_folder_inside_is_refused() {
    let tree = Tree::new("linked-folder-inside");
    let target = tree.folder.join("real");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("names.yml"), "id: names\n").unwrap();
    ports::Files::make_link(&host::Disk, &target, &tree.folder.join("sub")).unwrap();
    assert_eq!(rule_yaml_path(&host::Disk, &tree.folder, "sub/names.yml", &[]), Err("ast-grep rule sub/names.yml meets a link: cctao opens a rule YAML without following links (override: ast_grep_rule_through_links)".to_string()));
}

#[test]
fn missing_file_reports_read_failure() {
    let tree = Tree::new("missing");
    let err = rule_yaml_path(&host::Disk, &tree.folder, "missing.yml", &[]).unwrap_err();
    assert!(err.starts_with("cannot read ast-grep rule missing.yml: "), "{err}");
}

#[test]
fn a_check_under_a_missing_folder_cannot_be_read() {
    let got = rule_yaml_path(&host::Disk, Path::new("/nonexistent-engines-rule-folder"), "names.yml", &[]);
    let stderr = got.expect_err("a missing folder has no rule YAML");
    assert!(stderr.starts_with("cannot read ast-grep rule names.yml: "), "{stderr}");
}
