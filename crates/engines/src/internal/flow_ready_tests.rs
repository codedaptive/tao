// codechi:test zut
use crate::flow_ready::flow_ready;
use crate::host::Host;
use crate::types::{EngineVersion, Stop};
use procio::Cmd;
use rules::RuleFile;
use std::cell::Cell;
use std::path::Path;

#[test]
fn flow_ready_returns_the_folder_or_its_stop() {
    let run = |_: &Cmd| panic!("flow_ready must not run the engine");
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    let stop = Stop::NotAvailable { why: "folder not resolved".into() };
    let repo = Path::new("/repo");
    for (name, engine, check, version, folder, want) in [
        ("ready", "ruff", "E711", Some("0.17.4"), Ok(repo), Ok(repo)),
        ("older", "ruff", "E711", Some("0.16.0"), Ok(repo), Ok(repo)),
        ("unread", "ruff", "E711", None, Ok(repo), Ok(repo)),
        ("below list", "shellcheck", "SC2086", Some("0.10.0"), Ok(repo), Ok(repo)),
        ("unresolved", "shellcheck", "SC2086", Some("0.6.0"), Err(&stop), Err(stop.clone())),
        ("missing json1", "shellcheck", "SC2086", Some("0.6.0"), Ok(repo),
            Err(Stop::NotAvailable { why: "shellcheck 0.6.0 lacks -f json1, which cctao uses for this rule; install shellcheck 0.7.0 or later".into() })),
    ] {
        let text = format!("version = 1\n[[rule]]\nid = 'r'\nengine = '{engine}'\ncheck = '{check}'\nfix = 'f'\n");
        let rule = RuleFile::parse(&text, Path::new(".")).unwrap().rules.remove(0);
        let versions = [EngineVersion { engine: rule.engine, version: version.map(str::to_string) }];
        assert_eq!(flow_ready(&rule, folder, &host, &versions, &|_| Ok(vec!["a.sh".into()])), want, "{name}");
    }
}
