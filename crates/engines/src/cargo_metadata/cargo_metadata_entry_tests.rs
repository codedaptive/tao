// codechi:test rit
//! Unit test for cargo_metadata_entry.rs: the fields of `CARGO_METADATA`, its params' check, its version read from
//! cargo 1.95.0's `--version` output, its refusal, and its reader that never reads. Nothing runs.

use super::CARGO_METADATA as E;
use crate::entry::{Params, Pick};
use procio::Output;
use rules::Engine;
use serde_json::{json, Map, Value};
use std::path::Path;

fn out(stdout: &[u8]) -> Output {
    Output { code: Some(0), stdout: stdout.to_vec(), stderr: Vec::new() }
}

fn params(value: Value) -> Map<String, Value> {
    let Value::Object(map) = value else { panic!("not an object") };
    map
}

#[test]
fn cargo_metadata_entry_fields() {
    assert_eq!((E.name, E.engine, E.program), ("cargo-metadata", Engine::CargoMetadata, "cargo"));
    assert_eq!(E.needs, ["cargo"]);
    assert_eq!(E.never, None);
    assert!(E.args.is_empty() && E.after.is_empty());
    assert_eq!(E.pick, Pick::None);
    assert_eq!(E.config, None);

    let Params::Flow { check } = E.params else { panic!("{:?}", E.params) };
    assert_eq!(check("layers", &params(json!({"layers": ["a"]}))), Ok(()));
    assert!(check("layers", &params(json!({}))).is_err());

    let probe = E.version.unwrap();
    assert_eq!(probe.args, ["--version"]);
    assert!(probe.wrap.is_none());
    assert_eq!((probe.read)(&out(b"cargo 1.95.0 (f2d3ce0bd 2026-03-21)\n")), Some("1.95.0".to_string()));

    assert_eq!((E.refuse)("layers"), None);
    assert_eq!((E.refuse)("deps").as_deref(), Some("cargo-metadata has one check, layers"));
    assert_eq!((E.unknown)(&out(b"layers"), "layers"), None);
    assert!((E.read)(&out(br#"{"packages": []}"#), "layers", Path::new("/w"), Path::new("/w")).is_err());
}
