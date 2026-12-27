// codechi:test zut
use super::RUFF;
use crate::host::Host;
use crate::types::Stop;
use rules::RuleFile;
use std::cell::Cell;
use std::path::Path;

#[test]
fn the_entry_refuses_to_run_without_the_merge() {
    let folder = Path::new("/work/project");
    let text = "version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\n";
    let file = RuleFile::parse(text, folder).unwrap();
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &|_| panic!("unmerged ruff ran"),
        on_path: &|_| panic!("unmerged ruff looked up a program"),
        raw_chars: &Cell::new(None),
        skipped: &Default::default(),
        uncertain: &Default::default(),
        base: None,
        only: &[],
        settings: &[],
    };
    let stderr = "a ruff rule runs only under the merge with the project's ruff settings".into();
    assert_eq!((RUFF.run)(&RUFF, &file.rules[0], folder, &host), Err(Stop::Failed { code: None, stderr }));
}
