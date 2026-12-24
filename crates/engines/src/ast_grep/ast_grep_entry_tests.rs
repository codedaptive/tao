// codechi:test zut
//! ZUT for ast_grep_entry.rs: what `AST_GREP` needs, the scan command `entry_cmd` builds from it with and without paths
//! given (`narrow_cmd`), its reader on a fixed match line, and the version read from fixed output. Nothing runs.

use super::AST_GREP;
use crate::entry::{entry_cmd, narrow_cmd};
use crate::Hit;
use procio::Output;
use rules::{Engine, RelPath};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

#[test]
fn the_entry_is_ast_grep_needing_ast_grep() {
    assert_eq!((AST_GREP.name, AST_GREP.engine, AST_GREP.program), ("ast-grep", Engine::AstGrep, "ast-grep"));
    assert_eq!(AST_GREP.needs, ["ast-grep"]);
    assert_eq!(AST_GREP.never, None);
}

#[test]
fn the_command_scans_with_the_rule_file_in_stream_json_from_the_folder() {
    let cmd = entry_cmd(&AST_GREP, OsStr::new("/tmp/cctao-ast-grep-1-0.yml"), &[], None, Path::new("/w/repo"), crate::fake_ports::fake_ports());
    assert_eq!(cmd.program, "ast-grep");
    assert_eq!(cmd.args, ["scan", "--custom-languages", "ignore", "--no-ignore", "dot", "--rule", "/tmp/cctao-ast-grep-1-0.yml", "--json=stream"]);
    assert_eq!(cmd.cwd, Some(PathBuf::from("/w/repo")));
}

#[test]
fn the_command_is_narrowed_to_the_paths_given() {
    let rows: [(&str, &[&str], &[&str]); 2] = [
        ("no paths: the folder", &[], &["scan", "--custom-languages", "ignore", "--no-ignore", "dot", "--rule", "r.yml", "--json=stream"]),
        ("paths after the options", &["src", "a.js"], &["scan", "--custom-languages", "ignore", "--no-ignore", "dot", "--rule", "r.yml", "--json=stream", "./src", "./a.js"]),
    ];
    for (name, only, want) in rows {
        let only: Vec<RelPath> = only.iter().map(|path| RelPath::new(path)).collect();
        let (mut cmd, paths) = narrow_cmd(&AST_GREP, entry_cmd(&AST_GREP, OsStr::new("r.yml"), &[], None, Path::new("/w/repo"), crate::fake_ports::fake_ports()), Path::new("/w/repo"), &only, crate::fake_ports::fake_ports().files);
        cmd.args.extend(paths);
        assert_eq!(cmd.args, want, "{name}");
    }
}

#[test]
fn the_command_sets_nothing_else_and_passes_no_config() {
    let cmd = entry_cmd(&AST_GREP, OsStr::new("r.yml"), &[], Some("sgconfig.yml"), Path::new("/w"), crate::fake_ports::fake_ports());
    assert_eq!(cmd.args, ["scan", "--custom-languages", "ignore", "--no-ignore", "dot", "--rule", "r.yml", "--json=stream"]);
    assert!(cmd.env.is_empty() && cmd.env_remove.is_empty() && cmd.stdin.is_empty());
    assert_eq!(cmd.timeout, None);
}

#[test]
fn the_reader_reads_match_lines_whatever_the_check() {
    // Hand-built in ast-grep's --json=stream shape; its line and column are 0-based.
    let line = br#"{"file":"src/a.js","range":{"start":{"line":0,"column":12}},"message":"matched name","ruleId":"names"}"#;
    let out = Output { code: Some(0), stdout: line.to_vec(), stderr: Vec::new() };
    let want = Hit { path: RelPath::new("src/a.js"), line: Some(1), col: Some(13), what: "matched name".to_string() };
    let got = (AST_GREP.read)(&out, "rules/names.yml", Path::new("/w/repo"), Path::new("/w/repo"));
    assert_eq!(got, Ok(vec![want]));
}

#[test]
fn the_version_is_read_from_ast_grep_version_with_custom_languages_ignored() {
    let probe = AST_GREP.version.unwrap();
    assert_eq!(probe.args, ["--custom-languages", "ignore", "--version"]);
    let out = Output { code: Some(0), stdout: b"ast-grep 0.39.6\n".to_vec(), stderr: Vec::new() };
    assert_eq!((probe.read)(&out), Some("0.39.6".to_string()));
}
