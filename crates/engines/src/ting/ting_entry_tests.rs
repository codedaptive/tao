// codechi:test zut
use super::TING;
use crate::entry::entry_cmd;
use crate::ParseError;
use procio::Output;
use rules::Engine;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

#[test]
fn the_entry_is_never_available_needs_nothing_and_reads_no_version() {
    assert_eq!((TING.name, TING.engine, TING.program), (Engine::Tessera.name(), Engine::Tessera, "ts"));
    assert_eq!(TING.never, Some(format!("no adapter for {} in this build", Engine::Tessera.name()).as_str()));
    assert!(TING.needs.is_empty());
    assert!(TING.version.is_none());
}

#[test]
fn runs_ts_slop_json_in_the_folder_and_nothing_else() {
    let cmd = entry_cmd(&TING, OsStr::new("slop"), &[], Some("ts.toml"), Path::new("/w/repo/kit"), crate::fake_ports::fake_ports());
    assert_eq!(cmd.program, OsString::from("ts"));
    assert_eq!(cmd.args, vec![OsString::from("slop"), OsString::from("--json")]);
    assert_eq!(cmd.cwd, Some(PathBuf::from("/w/repo/kit")));
    assert!(cmd.env.is_empty());
    assert!(cmd.env_remove.is_empty());
    assert!(cmd.stdin.is_empty());
    assert_eq!(cmd.timeout, None);
}

#[test]
fn the_reader_says_tessera_has_none() {
    let out = Output { code: Some(0), stdout: b"[]".to_vec(), stderr: Vec::new() };
    let got = (TING.read)(&out, "slop", Path::new("/w"), Path::new("/w"));
    assert_eq!(got, Err(ParseError { why: format!("{} has no reader", Engine::Tessera.name()) }));
}
