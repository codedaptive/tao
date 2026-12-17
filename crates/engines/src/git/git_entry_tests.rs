// codechi:test rit
use super::GIT;
use crate::entry::{Params, Pick};
use procio::Output;
use rules::Engine;
use serde_json::{json, Map, Value};
use std::path::Path;

fn out(code: i32, stdout: &[u8]) -> Output {
    Output { code: Some(code), stdout: stdout.to_vec(), stderr: Vec::new() }
}

fn params(value: Value) -> Map<String, Value> {
    let Value::Object(map) = value else { panic!("not an object") };
    map
}

#[test]
fn the_entry_is_git_needing_git_and_passing_nothing() {
    assert_eq!((GIT.name, GIT.engine, GIT.program), ("git", Engine::Git, "git"));
    assert_eq!(GIT.needs, ["git"]);
    assert_eq!(GIT.never, None);
    assert_eq!(GIT.pick, Pick::None);
    assert_eq!(GIT.config, None);
    assert!(GIT.args.is_empty() && GIT.after.is_empty());
}

#[test]
fn the_params_are_checked_by_git_params_for_the_rules_check() {
    let Params::Flow { check } = GIT.params else { panic!("{:?}", GIT.params) };
    let ratio = json!({"max_ratio": 1.5, "floor": 40, "test_paths": ["tests/**"]});
    let co = json!({"changed": ["src/*.rs"], "with": ["docs/A.md"]});
    assert_eq!(check("test_ratio", &params(ratio.clone())), Ok(()));
    assert_eq!(check("co_change", &params(co.clone())), Ok(()));
    assert_eq!(check("change_adds", &params(json!({"changed": ["docs/**"], "adds": ["^version: "]}))), Ok(()));
    assert_eq!(check("line_refs", &params(json!({"extensions": ["rs"]}))), Ok(()));
    assert!(check("line_refs", &params(json!({"extensions": [".rs"]}))).is_err());
    assert!(check("co_change", &params(ratio)).is_err());
    assert!(check("test_ratio", &params(co)).is_err());
}

#[test]
fn the_version_is_the_word_after_git_version() {
    let probe = GIT.version.unwrap();
    assert_eq!(probe.args, ["--version"]);
    assert_eq!((probe.read)(&out(0, b"git version 2.39.5 (Apple Git-154)\n")), Some("2.39.5".to_string()));
    assert_eq!((probe.read)(&out(0, b"git version 2.47.1\n")), Some("2.47.1".to_string()));
}

#[test]
fn implemented_checks_are_not_refused_and_git_never_says_a_check_is_unknown() {
    assert_eq!((GIT.refuse)("test_ratio"), None);
    assert_eq!((GIT.refuse)("co_change"), None);
    assert_eq!((GIT.refuse)("change_adds"), None);
    assert_eq!((GIT.refuse)("line_refs"), None);
    assert!((GIT.refuse)("other").is_some());
    assert_eq!((GIT.unknown)(&out(1, b"test_ratio unknown"), "test_ratio"), None);
}

#[test]
fn the_reader_reads_nothing() {
    assert!((GIT.read)(&out(0, b"diff --git a b\n"), "test_ratio", Path::new("/r"), Path::new("/r")).is_err());
}
