// codechi:test zit
use crate::support::{binary, detected, interactive_install, skill, Fixture};
use cli::{Harness, InstallArgs, SKILL_TEXT};
use std::fs;

#[test]
fn foreign_file_at_skill_path_is_kept() {
    let f = Fixture::new();
    let file = skill(&f.host.home, ".claude");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, b"user's skill").unwrap();
    let args = InstallArgs { yes: true, ..Default::default() };
    let (status, out, _) = f.install(&args);
    assert_eq!(status, 0);
    assert_eq!(fs::read(&file).unwrap(), b"user's skill");
    assert!(out.lines().any(|line| line.starts_with("kept ") && line.contains(file.to_str().unwrap())), "{out}");
    assert_eq!(f.uninstall().0, 0);
    assert_eq!(fs::read(&file).unwrap(), b"user's skill");
}

#[test]
fn reinstall_replaces_what_install_placed() {
    let f = Fixture::new();
    fs::create_dir(f.host.home.join(".claude")).unwrap();
    let args = InstallArgs { yes: true, ..Default::default() };
    assert_eq!(f.install(&args).0, 0);
    fs::write(skill(&f.host.home, ".claude"), b"stale skill").unwrap();
    fs::write(&f.host.exe, b"updated executable").unwrap();
    let (status, _, _) = f.install(&args);
    assert_eq!(status, 0);
    let binary = binary(&f.host.home);
    let file = skill(&f.host.home, ".claude");
    assert_eq!(fs::read(&binary).unwrap(), b"updated executable");
    assert_eq!(fs::read_to_string(&file).unwrap(), SKILL_TEXT);
    assert_eq!(f.uninstall().0, 0);
    assert!(!binary.exists());
    assert!(!file.exists());
}

#[test]
fn yes_wires_every_detected_harness_with_the_skill_text() {
    let f = Fixture::new();
    detected(&f);
    let args = InstallArgs { yes: true, ..Default::default() };
    assert_eq!(f.install(&args).0, 0);
    assert_eq!(fs::read_to_string(skill(&f.host.home, ".claude")).unwrap(), SKILL_TEXT);
    assert_eq!(fs::read_to_string(skill(&f.host.home, ".grok")).unwrap(), SKILL_TEXT);
    assert!(!f.host.home.join(".codex").exists());
}

#[test]
fn undetected_explicit_target_is_not_wired_and_is_noted() {
    let f = Fixture::new();
    detected(&f);
    let args = InstallArgs { targets: Some(vec![Harness::Codex]), ..Default::default() };
    let (status, out, _) = f.install(&args);
    assert_eq!(status, 0);
    assert!(!skill(&f.host.home, ".claude").exists());
    assert!(!skill(&f.host.home, ".grok").exists());
    assert!(!f.host.home.join(".codex").exists());
    let note = format!("codex not found (no .codex folder in {}); not wired", engines::HOME_VAR);
    assert!(out.lines().any(|line| line == note), "{out}");
}

#[test]
fn local_wires_project_instead_of_home() {
    let f = Fixture::new();
    fs::create_dir(f.host.home.join(".claude")).unwrap();
    let args = InstallArgs { yes: true, local: true, ..Default::default() };
    assert_eq!(f.install(&args).0, 0);
    assert_eq!(fs::read_to_string(skill(&f.host.cwd, ".claude")).unwrap(), SKILL_TEXT);
    assert!(!skill(&f.host.home, ".claude").exists());
}

#[test]
fn interactive_picker_receives_detected_harnesses_and_wires_only_selection() {
    let mut f = Fixture::new();
    detected(&f);
    f.host.interactive = true;
    let mut calls = 0;
    let (status, _) = interactive_install(&f, &mut |choices| {
        calls += 1;
        assert_eq!(choices, &[Harness::Claude, Harness::Grok]);
        Ok(vec![Harness::Grok])
    });
    assert_eq!(status, 0);
    assert_eq!(calls, 1);
    assert!(!skill(&f.host.home, ".claude").exists());
    assert_eq!(fs::read_to_string(skill(&f.host.home, ".grok")).unwrap(), SKILL_TEXT);
    assert!(!f.host.home.join(".codex").exists());
}

#[test]
fn noninteractive_without_yes_or_targets_wires_nothing_and_explains_how() {
    let f = Fixture::new();
    detected(&f);
    let (status, out, _) = f.install(&InstallArgs::default());
    assert_eq!(status, 0);
    assert!(!skill(&f.host.home, ".claude").exists());
    assert!(!skill(&f.host.home, ".grok").exists());
    assert!(!f.host.home.join(".codex").exists());
    let note = "no terminal to ask which harnesses to wire, so none was; to wire them, run cctao install --target claude,grok -y";
    assert!(out.lines().any(|line| line == note), "{out}");
}

#[test]
fn a_regular_file_is_not_a_detected_harness() {
    let f = Fixture::new();
    let file = f.host.home.join(".claude");
    fs::write(&file, b"keep").unwrap();
    let (status, out, err) = f.install(&InstallArgs { yes: true, ..Default::default() });
    assert_eq!(status, 0, "{err}");
    let note = format!("no harness found (looked for .claude, .codex, .grok in {}); no skill wired", engines::HOME_VAR);
    assert!(out.lines().any(|line| line == note), "{out}");
    assert_eq!(fs::read(file).unwrap(), b"keep");
    assert!(!skill(&f.host.home, ".claude").exists());
}

#[cfg(unix)]
#[test]
fn local_install_leaves_a_dangling_harness_link_untouched() {
    let f = Fixture::new();
    fs::create_dir(f.host.home.join(".claude")).unwrap();
    let link = f.host.cwd.join(".claude");
    let target = f.host.cwd.join("missing");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let (status, _, err) = f.install(&InstallArgs { yes: true, local: true, ..Default::default() });
    assert_eq!(status, 1, "{err}");
    assert!(err.starts_with(&format!("cctao: cannot install: {}: already exists", link.display())), "{err}");
    assert_eq!(fs::read_link(link).unwrap(), target);
    assert!(!target.exists());
}

#[cfg(unix)]
#[test]
fn a_failed_skill_write_stops_wiring_later_harnesses() {
    let f = Fixture::new();
    detected(&f);
    let first = skill(&f.host.home, ".claude");
    let parent = first.parent().unwrap();
    fs::create_dir_all(parent).unwrap();
    let (status, _, err) = crate::support::with_mode(parent, 0o555, || {
        f.install(&InstallArgs { yes: true, ..Default::default() })
    });
    assert_eq!(status, 1, "{err}");
    assert!(err.starts_with(&format!("cctao: cannot install: {}:", first.display())), "{err}");
    assert!(!first.exists());
    assert!(!skill(&f.host.home, ".grok").exists());
}
