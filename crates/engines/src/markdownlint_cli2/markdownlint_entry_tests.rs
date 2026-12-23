// codechi:test zut
use super::{markdownlint_version, MARKDOWNLINT};
use crate::entry::{entry_cmd, param_args, Pick};
use crate::ParamError;
use procio::Output;
use rules::Engine;
use serde_json::json;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

#[test]
fn markdownlint_entry_drives_the_command_version_and_refusal() {
    let entry = &MARKDOWNLINT;
    assert_eq!((entry.name, entry.engine, entry.program), ("markdownlint", Engine::Markdownlint, "markdownlint-cli2"));
    assert_eq!(entry.needs, ["markdownlint-cli2", "node"]);
    assert_eq!(entry.never, None);
    assert_eq!(entry.pick, Pick::File("--config"));
    let module = "/tmp/m/cctao.markdownlint-cli2.cjs";
    let cmd = entry_cmd(entry, OsStr::new(module), &[], Some("ignored.json"), Path::new("/w/docs"), crate::fake_ports::fake_ports());
    assert_eq!(cmd.program, OsString::from("markdownlint-cli2"));
    assert_eq!(cmd.args, ["--no-globs", "--config", module]);
    assert_eq!(cmd.cwd, Some(PathBuf::from("/w/docs")));
    assert!(cmd.env.is_empty() && cmd.env_remove.is_empty());
    let probe = entry.version.unwrap();
    assert_eq!(probe.args, ["--help"]);
    assert!(std::ptr::fn_addr_eq(probe.read, markdownlint_version as fn(&Output) -> Option<String>));
    assert!((entry.refuse)("MD 013").is_some());
    assert_eq!((entry.refuse)("line-length"), None);
    let why = "a markdownlint rule takes no params".to_string();
    assert_eq!(param_args(entry, &json!({"line_length": ["100"]})), Err(ParamError::Bad { name: "line_length".to_string(), why }));
}
