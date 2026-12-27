// codechi:test zut
use super::entry_cmd_tests::fake_entry;
use super::{run_plain_with, Entry, Params, Pick, Plain};
use crate::host::Host;
use crate::types::Hit;
use procio::{Cmd, Output};
use rules::{Engine, RelPath, Rule};
use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::path::Path;

#[test]
fn plain_with_concatenates_batches_and_counts_one_run() {
    let entry = Entry {
        engine: Engine::Pylint,
        read: |out, _, _, _| Ok(vec![Hit {
            path: RelPath::new("a.py"), line: None, col: None,
            what: String::from_utf8(out.stdout.clone()).unwrap(),
        }]),
        ..fake_entry(Pick::Arg("--select="), Params::Args(&[]), None)
    };
    let paths: Vec<OsString> = vec!["a".repeat(20_000).into(), "b".repeat(20_000).into()];
    let places = RefCell::new(Vec::new());
    let place = |index: usize, cmd: &Cmd, batch: &[OsString]| {
        places.borrow_mut().push((index, batch.to_vec()));
        let mut cmd = cmd.clone();
        cmd.args.push(format!("--batch={index}").into());
        cmd.args.extend_from_slice(batch);
        cmd
    };
    let runs = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        let index = runs.borrow().len();
        runs.borrow_mut().push(cmd.clone());
        Ok(Output { code: Some(0), stdout: if index == 0 { b"one".to_vec() } else { b"two".to_vec() }, stderr: vec![] })
    };
    let chars = Cell::new(None);
    let host = Host {
        ports: crate::fake_ports::fake_ports(), run: &run, on_path: &|_| true, raw_chars: &chars,
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let got = run_plain_with(&entry, &Rule::new("r", Engine::Pylint, "X"), Path::new("/engines-zut"), &host, &Plain { paths: Some(&paths), place: &place });
    let hit = |what: &str| Hit { path: RelPath::new("a.py"), line: None, col: None, what: what.into() };
    assert_eq!(got, Ok(vec![hit("one"), hit("two")]));
    assert_eq!(chars.get(), Some(6));
    assert_eq!(places.into_inner(), vec![(0, vec![]), (0, vec![paths[0].clone()]), (1, vec![paths[1].clone()])]);
    let runs = runs.into_inner();
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0].args, vec![OsString::from("check"), "--select=X".into(), ".".into(), "--batch=0".into(), paths[0].clone()]);
    assert_eq!(runs[1].args, vec![OsString::from("check"), "--select=X".into(), ".".into(), "--batch=1".into(), paths[1].clone()]);
}
