// codechi:test zut
use super::shell_files_with;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const TOP: &str = "/no/such/engines-zut-top";

struct Listed {
    got: Vec<PathBuf>,
    regular_asked: Vec<PathBuf>,
    head_asked: Vec<PathBuf>,
}

fn list(folder: &str, listed: &[&str], regular: &[&str], heads: &[(&str, &[u8])]) -> Listed {
    let top = Path::new(TOP);
    let regular: Vec<PathBuf> = regular.iter().map(|name| top.join(name)).collect();
    let heads: HashMap<PathBuf, Vec<u8>> = heads.iter().map(|(name, bytes)| (top.join(name), bytes.to_vec())).collect();
    let regular_asked = RefCell::new(Vec::new());
    let head_asked = RefCell::new(Vec::new());
    let is_regular = |path: &Path| {
        regular_asked.borrow_mut().push(path.to_path_buf());
        regular.iter().any(|known| known == path)
    };
    let head = |path: &Path| {
        head_asked.borrow_mut().push(path.to_path_buf());
        heads.get(path).cloned()
    };
    let listed: Vec<PathBuf> = listed.iter().map(PathBuf::from).collect();
    let got = shell_files_with(Path::new(folder), top, &listed, &is_regular, &head);
    Listed { got, regular_asked: regular_asked.into_inner(), head_asked: head_asked.into_inner() }
}

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

#[test]
fn an_untracked_script_listed_after_the_tracked_ones_is_kept() {
    let got = list(TOP, &["a.sh", "u.sh"], &["a.sh", "u.sh"], &[("a.sh", b"echo x\n"), ("u.sh", b"echo x\n")]).got;
    assert_eq!(got, paths(&["a.sh", "u.sh"]));
}

#[test]
fn a_symlinked_script_is_dropped_and_its_target_kept() {
    let listed = list(TOP, &["a.sh", "link.sh"], &["a.sh"], &[("a.sh", b"echo x\n")]);
    assert_eq!(listed.got, paths(&["a.sh"]));
    assert_eq!(listed.head_asked, [Path::new(TOP).join("a.sh")]);
    assert_eq!(listed.regular_asked, paths(&["/no/such/engines-zut-top/a.sh", "/no/such/engines-zut-top/link.sh"]));
}

#[test]
fn an_extensionless_symlink_is_dropped_and_its_head_never_read() {
    let listed = list(TOP, &["runlink"], &[], &[("runlink", b"#!/bin/sh\n")]);
    assert_eq!(listed.got, Vec::<PathBuf>::new());
    assert_eq!(listed.head_asked, Vec::<PathBuf>::new());
}

#[test]
fn a_path_outside_the_folder_is_dropped_and_not_probed() {
    let names = ["other/x.sh", "sub/s.sh"];
    let listed = list("/no/such/engines-zut-top/sub", &names, &names, &[("sub/s.sh", b"echo x\n")]);
    assert_eq!(listed.head_asked, [Path::new(TOP).join("sub/s.sh")]);
    assert_eq!(listed.got, paths(&["s.sh"]));
    assert_eq!(listed.regular_asked, paths(&["/no/such/engines-zut-top/sub/s.sh"]));
}

#[test]
fn a_vanished_path_is_dropped() {
    let got = list(TOP, &["gone.sh", "a.sh"], &["a.sh"], &[("a.sh", b"echo x\n")]).got;
    assert_eq!(got, paths(&["a.sh"]));
}

#[test]
fn an_extensionless_file_with_a_shell_shebang_is_kept() {
    let listed = list(TOP, &["run"], &["run"], &[("run", b"#!/usr/bin/env bash\necho run\n")]);
    assert_eq!(listed.got, paths(&["run"]));
    assert_eq!(listed.head_asked, paths(&["/no/such/engines-zut-top/run"]));
}

#[test]
fn a_shebang_of_another_shell_is_dropped() {
    let got = list(TOP, &["run"], &["run"], &[("run", b"#!/bin/zsh\n")]).got;
    assert_eq!(got, Vec::<PathBuf>::new());
}

#[test]
fn a_file_head_cannot_read_is_dropped() {
    let got = list(TOP, &["run"], &["run"], &[]).got;
    assert_eq!(got, Vec::<PathBuf>::new());
}

#[test]
fn only_the_shell_extensions_are_kept_and_their_heads_are_read() {
    let names = ["a.bash", "b.ksh", "c.dash", "d.shx", "e.py"];
    let listed = list(TOP, &names, &names, &[("a.bash", b"echo x\n"), ("b.ksh", b"echo x\n"), ("c.dash", b"echo x\n")]);
    assert_eq!(listed.got, paths(&["a.bash", "b.ksh", "c.dash"]));
    let top = Path::new(TOP);
    assert_eq!(listed.head_asked, [top.join("a.bash"), top.join("b.ksh"), top.join("c.dash")]);
}

#[test]
fn a_shell_extension_accepts_a_shell_shebang_or_no_shebang() {
    let long = format!("{:<257}\necho long\n", "#!/bin/bash");
    let zsh_256 = format!("{:<256}\n", "#!/bin/zsh");
    let zsh_257 = format!("{:<257}\n", "#!/bin/zsh");
    for (name, head, expected) in [
        ("g.sh", zsh_256.as_str(), paths(&[])),
        ("h.sh", zsh_257.as_str(), paths(&["h.sh"])),
        ("f.sh", long.as_str(), paths(&["f.sh"])),
        ("a.sh", "#!/bin/zsh\n", paths(&[])),
        ("bare.sh", "#!\n", paths(&["bare.sh"])),
        ("spaces.sh", "#!   \r\n", paths(&["spaces.sh"])),
        ("other.sh", "#! /bin/zsh\n", paths(&[])),
        ("b.bash", "#!/usr/bin/env fish\n", paths(&[])),
        ("c.sh", "#!/bin/bash\n", paths(&["c.sh"])),
        ("d.sh", "", paths(&["d.sh"])),
        ("e.sh", "echo hi\n", paths(&["e.sh"])),
    ] {
        let listed = list(TOP, &[name], &[name], &[(name, head.as_bytes())]);
        assert_eq!(listed.got, expected, "{name}");
    }
}

#[test]
fn a_shell_extension_with_an_unreadable_head_is_dropped() {
    let listed = list(TOP, &["a.sh"], &["a.sh"], &[]);
    assert!(listed.got.is_empty());
    assert_eq!(listed.head_asked, [Path::new(TOP).join("a.sh")]);
}

#[test]
fn paths_come_back_relative_to_the_folder() {
    let names = ["sub/deep/d.sh", "sub/e.sh"];
    let heads: &[(&str, &[u8])] = &[("sub/deep/d.sh", b"echo x\n"), ("sub/e.sh", b"echo x\n")];
    let got = list("/no/such/engines-zut-top/sub", &names, &names, heads).got;
    assert_eq!(got, paths(&["deep/d.sh", "e.sh"]));
}

#[test]
fn nothing_listed_gives_none() {
    let listed = list(TOP, &[], &[], &[]);
    assert_eq!(listed.got, Vec::<PathBuf>::new());
    assert_eq!(listed.regular_asked, Vec::<PathBuf>::new());
}
