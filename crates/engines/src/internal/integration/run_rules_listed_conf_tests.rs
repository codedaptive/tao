// codechi:test rit
//! Zone integration test for run_rules_listed.rs over a real temporary Cargo folder (`clippy_conf_free` looks for its
//! `Cargo.toml` on disk), with a fake host answering `cargo metadata` and counting each `cargo clippy` run, and a fake
//! flow that runs only the rule's check run.

use crate::entry::{entry_cmd, TempDir};
use crate::entry_of::entry_of;
use crate::host::Host;
use crate::run_rules_listed::run_rules_listed;
use crate::types::Stop;
use procio::{Cmd, Output, ProcError};
use rules::{Rule, RuleFile};
use std::cell::{Cell, RefCell};
use std::ffi::OsStr;
use std::path::Path;

const NESTING: &str = r#"[[rule]]
id = "nesting"
engine = "clippy"
check = "clippy::excessive_nesting"
params = { max_nesting = 3 }
fix = "n"
"#;

const PLAIN: &str = r#"[[rule]]
id = "plain"
engine = "clippy"
check = "clippy::needless_return"
fix = "p"
[[rule]]
id = "other"
engine = "clippy"
check = "clippy::let_and_return"
fix = "o"
"#;

#[test]
fn a_threshold_rule_shares_clippys_pass_only_when_the_repository_has_no_clippy_conf() {
    let folder = TempDir::write("conf", "Cargo.toml", "[package]\nname = \"conf\"\nversion = \"0.1.0\"\n").unwrap();
    let manifest = folder.path.join("Cargo.toml");
    let free = format!(r#"{{"packages":[{{"manifest_path":{:?}}}]}}"#, manifest.to_str().unwrap());
    // (case, rules, `cargo metadata`'s exit and stdout or None when it must not run, `cargo clippy` runs, metadata
    // runs)
    let rows: [(&str, String, Option<(i32, &str)>, usize, usize); 3] = [
        ("conf free: one shared pass", format!("{NESTING}{PLAIN}"), Some((0, &free)), 1, 1),
        ("metadata fails: the threshold rule alone", format!("{NESTING}{PLAIN}"), Some((101, "")), 2, 1),
        ("no threshold rule: metadata never asked", PLAIN.to_string(), None, 1, 0),
    ];
    for (case, rules, metadata, clippy_runs, metadata_runs) in rows {
        let file = RuleFile::parse(&format!("version = 1\nowner = \"repo\"\n{rules}"), Path::new(".")).unwrap();
        let log = RefCell::new(Vec::new());
        let run = |cmd: &Cmd| -> Result<Output, ProcError> {
            let first = cmd.args[0].to_string_lossy().into_owned();
            let (code, stdout) = match first.as_str() {
                "metadata" => metadata.unwrap_or_else(|| panic!("{case}: cargo metadata must not run")),
                "clippy" => (0, ""),
                _ => panic!("{case}: unexpected run {cmd:?}"),
            };
            log.borrow_mut().push(first);
            Ok(Output { code: Some(code), stdout: stdout.as_bytes().to_vec(), stderr: Vec::new() })
        };
        let hits = |rule: &Rule, folder: Result<&Path, &Stop>, host: &Host| {
            let cmd = entry_cmd(entry_of(rule.engine), OsStr::new(&rule.check), &[], None, folder.unwrap());
            (host.run)(&cmd).map(|_| Vec::new()).map_err(|_| Stop::Failed { code: None, stderr: "check".into() })
        };
        let host = Host { run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
        let got = run_rules_listed(&file, Ok(&folder.path), &[], &host, &[], None, None, &hits, &|_, _, _, _| Vec::new());
        assert_eq!(got.len(), file.rules.len(), "{case}");
        let log = log.into_inner();
        assert_eq!(log.iter().filter(|first| *first == "clippy").count(), clippy_runs, "{case}: {log:?}");
        assert_eq!(log.iter().filter(|first| *first == "metadata").count(), metadata_runs, "{case}: {log:?}");
    }
}
