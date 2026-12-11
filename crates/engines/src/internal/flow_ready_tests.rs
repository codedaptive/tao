use crate::flow_ready::flow_ready;
use crate::host::Host;
use crate::types::Stop;
use procio::Cmd;
use rules::RuleFile;
use std::cell::Cell;
use std::path::Path;

#[test]
fn flow_ready_returns_the_folder_or_its_stop() {
    let rule = RuleFile::parse("version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\n", Path::new(".")).unwrap().rules.remove(0);
    let run = |_: &Cmd| panic!("flow_ready must not run the engine");
    let host = Host { run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
    let stop = Stop::NotAvailable { why: "folder not resolved".into() };
    for (name, folder, want) in [
        ("ready", Ok(Path::new("/repo")), Ok(Path::new("/repo"))),
        ("unresolved", Err(&stop), Err(stop.clone())),
    ] {
        assert_eq!(flow_ready(&rule, folder, &host, &[], &|_| Ok(vec![])), want, "{name}");
    }
}
