// codechi:test zit

use super::super::read_rule_yaml::read_rule_yaml;
use rules::RuleSetting;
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
    assert_eq!(read_rule_yaml(&host::Disk, &tree.folder, "sub/names.yml", &[]), Ok("id: nested\n".into()));
}

#[test]
fn a_linked_folder_on_the_walk_is_refused() {
    let tree = Tree::new("linked-folder");
    fs::create_dir(tree.folder.join("real")).unwrap();
    fs::write(tree.folder.join("real/names.yml"), "id: nested\n").unwrap();
    ports::Files::make_link(&host::Disk, &tree.folder.join("real"), &tree.folder.join("sub")).unwrap();
    assert_eq!(
        read_rule_yaml(&host::Disk, &tree.folder, "sub/names.yml", &[]),
        Err("ast-grep rule sub/names.yml meets a link: cctao opens a rule YAML without following links (override: ast_grep_rule_through_links)".into())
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
    assert_eq!(read_rule_yaml(&host::Disk, &tree.folder, "names.yml", &[]), Ok(text));
}

#[test]
fn file_inside_folder_is_read() {
    let tree = Tree::new("inside");
    assert_eq!(read_rule_yaml(&host::Disk, &tree.folder, "names.yml", &[]), Ok("id: names\n".to_string()));
}

#[test]
fn parent_file_outside_folder_is_refused() {
    let tree = Tree::new("parent-outside");
    assert_eq!(
        read_rule_yaml(&host::Disk, &tree.folder, "../outside.yml", &[]),
        Err("ast-grep rule ../outside.yml is outside the rule file's folder (override: ast_grep_rule_outside_folder)".to_string())
    );
}

#[test]
fn hard_link_to_file_outside_folder_is_refused() {
    let tree = Tree::new("hard-link-outside");
    fs::hard_link(tree.root.join("outside.yml"), tree.folder.join("link.yml")).unwrap();
    assert_eq!(
        read_rule_yaml(&host::Disk, &tree.folder, "link.yml", &[]),
        Err("ast-grep rule link.yml has more than one hard link: cctao reads a rule YAML only when its folder holds the only link (override: ast_grep_rule_hard_linked)".to_string())
    );
}

#[test]
fn missing_file_reports_read_failure() {
    let tree = Tree::new("missing");
    let err = read_rule_yaml(&host::Disk, &tree.folder, "missing.yml", &[]).unwrap_err();
    assert!(err.starts_with("cannot read ast-grep rule missing.yml"), "{err}");
}

#[test]
fn a_resolved_directory_cannot_open_as_a_rule() {
    let tree = Tree::new("directory");
    fs::create_dir(tree.folder.join("directory.yml")).unwrap();
    assert_eq!(read_rule_yaml(&host::Disk, &tree.folder, "directory.yml", &[]),
        Err("ast-grep rule directory.yml is not a regular file".into()));
}

#[test]
fn outside_setting_reads_parent_and_climb_back_paths() {
    let tree = Tree::new("outside-setting");
    let settings = [RuleSetting::AstGrepRuleOutsideFolder];
    for (check, expected) in [("../outside.yml", "id: outside\n"), ("../rules/names.yml", "id: names\n")] {
        assert_eq!(read_rule_yaml(&host::Disk, &tree.folder, check, &settings), Ok(expected.into()), "{check}");
    }
}

#[cfg(unix)]
#[test]
fn climb_back_still_refuses_a_link_without_the_through_setting() {
    let tree = Tree::new("climb-back-link");
    fs::rename(tree.folder.join("names.yml"), tree.folder.join("target.yml")).unwrap();
    std::os::unix::fs::symlink(tree.folder.join("target.yml"), tree.folder.join("names.yml")).unwrap();
    assert_eq!(
        read_rule_yaml(&host::Disk, &tree.folder, "../rules/names.yml", &[RuleSetting::AstGrepRuleOutsideFolder]),
        Err("ast-grep rule ../rules/names.yml meets a link: cctao opens a rule YAML without following links (override: ast_grep_rule_through_links)".into())
    );
}

#[test]
fn outside_setting_follows_a_link_in_the_climbed_part() {
    let tree = Tree::new("outside-linked-parent");
    fs::create_dir(tree.root.join("real")).unwrap();
    fs::write(tree.root.join("real/x.yml"), "id: outside\n").unwrap();
    ports::Files::make_link(&host::Disk, &tree.root.join("real"), &tree.root.join("alias")).unwrap();
    assert_eq!(
        read_rule_yaml(&host::Disk, &tree.folder, "../alias/x.yml", &[RuleSetting::AstGrepRuleOutsideFolder]),
        Ok("id: outside\n".into())
    );
}

#[cfg(unix)]
#[test]
fn through_setting_reads_a_symlinked_yaml_inside() {
    let tree = Tree::new("through-file");
    std::os::unix::fs::symlink(tree.folder.join("names.yml"), tree.folder.join("link.yml")).unwrap();
    assert_eq!(
        read_rule_yaml(&host::Disk, &tree.folder, "link.yml", &[RuleSetting::AstGrepRuleThroughLinks]),
        Ok("id: names\n".into())
    );
}

#[cfg(unix)]
#[test]
fn through_setting_reads_a_linked_folder_inside() {
    let tree = Tree::new("through-folder");
    fs::create_dir(tree.folder.join("real")).unwrap();
    fs::write(tree.folder.join("real/x.yml"), "id: nested\n").unwrap();
    ports::Files::make_link(&host::Disk, &tree.folder.join("real"), &tree.folder.join("alias")).unwrap();
    assert_eq!(
        read_rule_yaml(&host::Disk, &tree.folder, "alias/x.yml", &[RuleSetting::AstGrepRuleThroughLinks]),
        Ok("id: nested\n".into())
    );
}

#[cfg(unix)]
#[test]
fn through_setting_needs_outside_setting_for_a_link_outside() {
    let tree = Tree::new("through-outside");
    std::os::unix::fs::symlink(tree.root.join("outside.yml"), tree.folder.join("link.yml")).unwrap();
    assert_eq!(
        read_rule_yaml(&host::Disk, &tree.folder, "link.yml", &[RuleSetting::AstGrepRuleThroughLinks]),
        Err("ast-grep rule link.yml is outside the rule file's folder (override: ast_grep_rule_outside_folder)".into())
    );
    assert_eq!(
        read_rule_yaml(&host::Disk, &tree.folder, "link.yml", &[RuleSetting::AstGrepRuleThroughLinks, RuleSetting::AstGrepRuleOutsideFolder]),
        Ok("id: outside\n".into())
    );
}

#[test]
fn hard_link_setting_reads_a_second_name_inside_or_outside() {
    let tree = Tree::new("hard-setting");
    fs::hard_link(tree.folder.join("names.yml"), tree.folder.join("second.yml")).unwrap();
    fs::hard_link(tree.root.join("outside.yml"), tree.folder.join("outside-link.yml")).unwrap();
    for (check, expected) in [("names.yml", "id: names\n"), ("outside-link.yml", "id: outside\n")] {
        assert_eq!(read_rule_yaml(&host::Disk, &tree.folder, check, &[RuleSetting::AstGrepRuleHardLinked]), Ok(expected.into()), "{check}");
    }
}

#[cfg(windows)]
#[test]
fn through_setting_reads_a_windows_junction() {
    let tree = Tree::new("through-junction");
    fs::create_dir(tree.folder.join("real")).unwrap();
    fs::write(tree.folder.join("real/x.yml"), "id: junction\n").unwrap();
    ports::Files::make_link(&host::Disk, &tree.folder.join("real"), &tree.folder.join("alias")).unwrap();
    assert_eq!(
        read_rule_yaml(&host::Disk, &tree.folder, "alias/x.yml", &[RuleSetting::AstGrepRuleThroughLinks]),
        Ok("id: junction\n".into())
    );
}

#[cfg(windows)]
#[test]
fn outside_setting_reads_an_absolute_drive_path() {
    let tree = Tree::new("drive-path");
    let path = tree.root.join("outside.yml");
    let text = path.to_str().unwrap();
    let check = text.strip_prefix(r"\\?\").unwrap_or(text);
    assert_eq!(
        read_rule_yaml(&host::Disk, &tree.folder, check, &[RuleSetting::AstGrepRuleOutsideFolder]),
        Ok("id: outside\n".into())
    );
}
