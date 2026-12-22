// codechi:test rit
//! Unit test for swift_package_entry.rs: the fields of `SWIFT_PACKAGE`, its params' check, its version read from
//! Swift 6.4.2's `swift --version` output on macOS, its refusal, and its reader that never reads. Nothing runs.

use super::SWIFT_PACKAGE as E;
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
fn swift_package_entry_fields() {
    assert_eq!((E.name, E.engine, E.program), ("swift-package", Engine::SwiftPackage, "swift"));
    assert_eq!(E.needs, ["swift"]);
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
    let mac = b"Apple Swift version 6.4.2 (swiftlang-6.4.2.1.9 clang-2100.4.1.1)\nTarget: arm64-apple-macosx27.3.0\n";
    assert_eq!((probe.read)(&out(mac)), Some("6.4.2".to_string()));

    assert_eq!((E.refuse)("layers"), None);
    assert_eq!((E.refuse)("deps").as_deref(), Some("swift-package has one check, layers"));
    assert_eq!((E.unknown)(&out(b"layers"), "layers"), None);
    assert!((E.read)(&out(br#"{"dependencies": []}"#), "layers", Path::new("/w"), Path::new("/w")).is_err());
}
