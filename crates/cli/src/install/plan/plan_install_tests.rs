// codechi:test zut
//! ZUT for plan_install.rs: placement, skill paths and the PATH note, from a made-up host. The fixtures are absolute
//! on each platform: on Windows each is under `C:` with `\` between names.

use std::ffi::OsString;
use std::path::PathBuf;

use super::plan_install;
use crate::{Harness, InstallArgs, InstallHost, InstallPlan};

/// The placed binary's file name (SPEC-platforms, "Names and folders").
const BIN: &str = if cfg!(windows) { "cctao.exe" } else { "cctao" };

/// `path`, written with `/`, as this platform's absolute path text.
fn native(path: &str) -> String {
    if cfg!(windows) { format!("C:{}", path.replace('/', "\\")) } else { path.to_string() }
}

fn p(path: &str) -> PathBuf {
    PathBuf::from(native(path))
}

fn path_var(dirs: &[&str]) -> Option<OsString> {
    Some(std::env::join_paths(dirs.iter().map(|dir| native(dir))).expect("no separator in a fixture"))
}

fn host() -> InstallHost {
    InstallHost {
        home: p("/home/ann"),
        path_var: path_var(&["/usr/bin", "/home/ann/.local/bin"]),
        exe: p(&format!("/tmp/dl/{BIN}")),
        cwd: p("/work/project"),
        prefixes: vec![p("/opt/homebrew"), p("/usr/local")],
        interactive: false,
    }
}

#[test]
fn a_plain_install_places_the_binary() {
    assert_eq!(
        plan_install(&InstallArgs::default(), &host(), &[]),
        InstallPlan { place: Some(p(&format!("/home/ann/.local/bin/{BIN}"))), skills: vec![], notes: vec![] }
    );
}

#[test]
fn under_a_package_prefix_nothing_is_copied() {
    let host = InstallHost { exe: p(&format!("/opt/homebrew/bin/{BIN}")), ..host() };
    let plan = plan_install(&InstallArgs::default(), &host, &[]);
    assert_eq!(plan.place, None);
    let exe = native(&format!("/opt/homebrew/bin/{BIN}"));
    let prefix = native("/opt/homebrew");
    assert_eq!(plan.notes, vec![format!("cctao not copied: {exe} is under {prefix}, which a package manager owns")]);
}

#[test]
fn a_prefix_is_matched_by_whole_folders_only() {
    let host = InstallHost { exe: p(&format!("/usr/localtools/{BIN}")), ..host() };
    let plan = plan_install(&InstallArgs::default(), &host, &[]);
    assert_eq!(plan.place, Some(p(&format!("/home/ann/.local/bin/{BIN}"))));
}

#[test]
fn no_place_copies_nothing() {
    let args = InstallArgs { no_place: true, ..Default::default() };
    let plan = plan_install(&args, &host(), &[]);
    assert_eq!(plan.place, None);
    assert_eq!(plan.notes, vec!["--no-place: cctao not copied"]);
}

#[test]
fn running_the_placed_binary_copies_nothing() {
    let host = InstallHost { exe: p(&format!("/home/ann/.local/bin/{BIN}")), ..host() };
    let plan = plan_install(&InstallArgs::default(), &host, &[]);
    assert_eq!(plan.place, None);
    assert!(plan.notes.is_empty(), "{:?}", plan.notes);
}

#[test]
fn skills_go_under_home_or_under_the_project_with_local() {
    let targets = [Harness::Claude, Harness::Grok];
    let home = plan_install(&InstallArgs::default(), &host(), &targets);
    assert_eq!(
        home.skills,
        vec![p("/home/ann/.claude/skills/cctao/SKILL.md"), p("/home/ann/.grok/skills/cctao/SKILL.md")]
    );
    let args = InstallArgs { local: true, ..Default::default() };
    let local = plan_install(&args, &host(), &[Harness::Claude]);
    assert_eq!(local.skills, vec![p("/work/project/.claude/skills/cctao/SKILL.md")]);
}

#[test]
fn a_bin_folder_off_path_is_noted() {
    let note = format!("{} is not on PATH; add it to run cctao by name", native("/home/ann/.local/bin"));
    let cases = [("PATH without it", path_var(&["/usr/bin", "/bin"])), ("PATH unset", None)];
    for (case, path_var) in cases {
        let host = InstallHost { path_var, ..host() };
        let plan = plan_install(&InstallArgs::default(), &host, &[]);
        assert_eq!(plan.notes, vec![note.clone()], "{case}");
    }
}

#[test]
fn a_path_entry_in_other_case_with_a_trailing_separator_names_the_bin_folder_on_windows_only() {
    let host = InstallHost { path_var: path_var(&["/HOME/Ann/.local/BIN/"]), ..host() };
    let plan = plan_install(&InstallArgs::default(), &host, &[]);
    let expected: Vec<String> = if cfg!(windows) {
        vec![]
    } else {
        vec!["/home/ann/.local/bin is not on PATH; add it to run cctao by name".to_string()]
    };
    assert_eq!(plan.notes, expected);
}

#[test]
fn nothing_in_the_bin_folder_needs_no_path_note() {
    let exe = native(&format!("/usr/local/bin/{BIN}"));
    let host = InstallHost { exe: PathBuf::from(&exe), path_var: Some(OsString::new()), ..host() };
    let plan = plan_install(&InstallArgs::default(), &host, &[]);
    assert_eq!(plan.place, None);
    let prefix = native("/usr/local");
    assert_eq!(plan.notes, vec![format!("cctao not copied: {exe} is under {prefix}, which a package manager owns")]);
}
