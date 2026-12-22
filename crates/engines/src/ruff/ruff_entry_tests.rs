// codechi:test zut
use super::RUFF;
use crate::entry::{entry_cmd, narrow_cmd};
use procio::Output;
use rules::{Engine, RelPath};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

fn os(items: &[&str]) -> Vec<OsString> {
    items.iter().map(OsString::from).collect()
}

#[test]
fn the_entry_is_ruff_needing_ruff() {
    assert_eq!((RUFF.name, RUFF.engine, RUFF.program), ("ruff", Engine::Ruff, "ruff"));
    assert_eq!(RUFF.needs, ["ruff"]);
    assert_eq!(RUFF.never, None);
}

#[test]
fn without_a_config_it_checks_one_rule_as_json_over_the_folder_with_no_cache() {
    let cmd = entry_cmd(&RUFF, OsStr::new("E711"), &[], None, Path::new("/w/py"), crate::fake_ports::fake_ports());
    assert_eq!(cmd.program, OsString::from("ruff"));
    assert_eq!(cmd.args, os(&["check", "--no-cache", "--output-format", "json", "--select=E711", "."]));
    assert_eq!(cmd.cwd, Some(PathBuf::from("/w/py")));
    assert!(cmd.env.is_empty() && cmd.env_remove.is_empty() && cmd.stdin.is_empty() && cmd.timeout.is_none());
}

#[test]
fn a_config_comes_before_the_folder_as_written() {
    let cmd = entry_cmd(&RUFF, OsStr::new("E711"), &[], Some("lint/ruff.toml"), Path::new("/w/py"), crate::fake_ports::fake_ports());
    assert_eq!(
        cmd.args,
        os(&["check", "--no-cache", "--output-format", "json", "--select=E711", "--config=lint/ruff.toml", "."])
    );
}

#[test]
fn option_like_check_and_config_are_single_value_arguments() {
    let cmd = entry_cmd(&RUFF, OsStr::new("--fix"), &[], Some("--isolated"), Path::new("/w/py"), crate::fake_ports::fake_ports());
    assert_eq!(cmd.args, os(&["check", "--no-cache", "--output-format", "json", "--select=--fix", "--config=--isolated", "."]));
}

/// The check run with and without paths given: `.` is replaced by `--force-exclude` and the folders that hold the
/// ruff files of `only` (`/w/py` does not exist, so no entry is a folder on disk).
#[test]
fn the_command_is_narrowed_to_the_paths_given() {
    let fixed = ["check", "--no-cache", "--output-format", "json", "--select=E711"];
    let rows: [(&str, Option<&str>, &[&str], &[&str]); 4] = [
        ("no paths: the folder", None, &[], &["."]),
        ("a nested file: force-exclude and its folder", None, &["src/a.py"], &["--force-exclude", "./src"]),
        ("a config stays ahead of the folders; a top-level file gives `.`", Some("ruff.toml"), &["a.py"], &["--config=ruff.toml", "--force-exclude", "."]),
        ("no ruff file among the paths: the folder", None, &["README.md"], &["."]),
    ];
    for (name, config, only, tail) in rows {
        let only: Vec<RelPath> = only.iter().map(|path| RelPath::new(path)).collect();
        let cmd = narrow_cmd(&RUFF, entry_cmd(&RUFF, OsStr::new("E711"), &[], config, Path::new("/w/py"), crate::fake_ports::fake_ports()), Path::new("/w/py"), &only);
        assert_eq!(cmd.args, os(&[&fixed[..], tail].concat()), "{name}");
    }
}

#[test]
fn the_version_is_read_from_ruff_dash_dash_version() {
    let probe = RUFF.version.unwrap();
    assert_eq!(probe.args, ["--version"]);
    let out = Output { code: Some(0), stdout: b"ruff 0.17.4\n".to_vec(), stderr: Vec::new() };
    assert_eq!((probe.read)(&out), Some("0.17.4".to_string()));
}
