// codechi:test zit
#![cfg(windows)]

use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

use engines::run_rules_versioned_at;
use rules::RuleOutcome;

#[path = "support/disk_ports.rs"]
mod disk_ports;
#[path = "support/git.rs"]
mod git;
#[path = "support/read_rule_file.rs"]
mod read_rule_file;
#[path = "support/temp_folder.rs"]
mod temp_folder;

struct PathGuard(Option<OsString>);

impl Drop for PathGuard {
    fn drop(&mut self) {
        match &self.0 {
            Some(path) => std::env::set_var("PATH", path),
            None => std::env::remove_var("PATH"),
        }
    }
}

struct DenyGuard {
    icacls: PathBuf,
    path: PathBuf,
    user: String,
}

impl Drop for DenyGuard {
    fn drop(&mut self) {
        let _ = procio::run(
            &procio::Cmd {
                args: vec![self.path.as_os_str().to_owned(), "/remove:d".into(), self.user.as_str().into()],
                ..procio::Cmd::new(self.icacls.as_os_str())
            },
            &host::SystemClock::default(),
        );
    }
}

#[test]
fn a_gitleaksignore_denied_read_by_an_acl_fails_the_rule_before_gitleaks_runs() {
    let folder = temp_folder::TempFolder::new("gitleaks-acl");
    git::git(&folder.0, &["init", "-q"], b"");
    let bin = folder.0.join("bin");
    fs::create_dir(&bin).unwrap();
    let marker = folder.0.join("gitleaks-ran");
    fs::write(
        bin.join("gitleaks.cmd"),
        format!(
            "@echo off\r\nif /I \"%~1\"==\"version\" echo 8.30.1\r\nif /I \"%~1\"==\"dir\" >\"{}\" echo ran\r\nexit /b 0\r\n",
            marker.display().to_string().replace('%', "%%")
        ),
    ).unwrap();
    let out = procio::run(
        &procio::Cmd { args: vec!["dir".into()], ..procio::Cmd::new(bin.join("gitleaks.cmd")) },
        &host::SystemClock::default(),
    ).unwrap();
    assert!(
        out.code == Some(0) && marker.exists(),
        "the gitleaks stand-in did not write its marker on dir: {:?}: {}",
        out.code,
        String::from_utf8_lossy(&out.stderr)
    );
    fs::remove_file(&marker).unwrap();
    let path_guard = PathGuard(std::env::var_os("PATH"));
    std::env::set_var(
        "PATH",
        std::env::join_paths(
            std::iter::once(bin).chain(std::env::split_paths(path_guard.0.as_deref().unwrap_or_default())),
        ).unwrap(),
    );
    fs::write(
        folder.0.join("tao.toml"),
        "version = 1\nowner = \"security-team\"\n[[rule]]\nid = \"aws-secret\"\nengine = \"gitleaks\"\nkind = \"security\"\ncheck = \"aws-access-token\"\nfix = \"Remove the exposed key.\"\n",
    ).unwrap();
    let file = read_rule_file::read_rule_file(&folder.0.join("tao.toml")).unwrap();
    let ignore = folder.0.join(".gitleaksignore");
    fs::write(&ignore, "config.py:aws-access-token:1\n").unwrap();
    let deny = DenyGuard {
        icacls: procio::which("icacls").unwrap(),
        path: ignore.clone(),
        user: std::env::var("USERNAME").unwrap(),
    };
    let out = procio::run(
        &procio::Cmd {
            args: vec![deny.path.as_os_str().to_owned(), "/deny".into(), format!("{}:(R)", deny.user).into()],
            ..procio::Cmd::new(deny.icacls.as_os_str())
        },
        &host::SystemClock::default(),
    ).unwrap();
    assert!(
        out.code == Some(0),
        "icacls failed to deny read access: {:?}: {}",
        out.code,
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(fs::read(&ignore).is_err(), "the runner bypasses the deny on .gitleaksignore");

    let result = run_rules_versioned_at(&file, &folder.0, &[], None, disk_ports::disk_ports());
    assert_eq!(result.runs.len(), 1);
    let RuleOutcome::Failed { stderr, .. } = &result.runs[0].outcome else {
        panic!("expected Failed, got {:?}", result.runs[0].outcome);
    };
    let why = stderr
        .strip_prefix("`.gitleaksignore` in the rule's folder cannot be read (")
        .and_then(|rest| {
            rest.strip_suffix("), so cctao cannot tell whether it lists findings to ignore and reads no findings under it")
        });
    assert!(why.is_some_and(|why| why.ends_with("(os error 5)")), "{stderr}");
    assert!(!marker.exists(), "gitleaks dir ran despite the unreadable ignore file");
}
