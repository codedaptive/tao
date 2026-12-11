use super::{run_ruff_merged, ProjectSettings, RuffMerge, Silencer, SilencerSource};
use crate::host::Host;
use crate::types::{Hit, Stop};
use procio::{Cmd, Output};
use rules::{RelPath, RuleFile, SettingsWin};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

const DIR: &str = "/work/project/cap-ruff";
const OWN_CONFIG_OUTPUT: &[u8] = br#"[{"code":"E711","filename":"/work/project/cap-ruff/example.py","location":{"row":3,"column":13},"message":"Comparison to `None` should be `cond is None`"},{"code":"E741","filename":"/work/project/cap-ruff/example.py","location":{"row":4,"column":1},"message":"Ambiguous variable name"}]"#;

#[test]
fn run_ruff_merged_filters_and_counts_the_check_run() {
    let e711 = Hit { path: RelPath::new("example.py"), line: Some(3), col: Some(13), what: "Comparison to `None` should be `cond is None`".into() };
    let f401 = Hit { path: RelPath::new("example.py"), line: Some(1), col: Some(8), what: "F401 `os` imported but unused".into() };
    let unknown = b"ruff failed\n  Cause: Unknown rule selector `ZZZ999` in `select` from the CLI\n";
    let rows: [(&str, &str, &str, &str, &[u8], &[u8], Result<Vec<Hit>, Stop>, Option<usize>); 6] = [
        ("tao", "r", "E7", "", include_bytes!("fixtures/e711_and_f401.json"), b"", Ok(vec![e711.clone()]), None),
        ("project minus tao", "ruff-project", "F", "", include_bytes!("fixtures/e711_and_f401.json"), b"", Ok(vec![f401]), None),
        ("own config excludes its selectors", "r", "E711", "config = 'ruff.toml'\n", OWN_CONFIG_OUTPUT, b"", Ok(vec![e711]), None),
        ("unknown", "r", "ZZZ999", "", b"", unknown, Err(Stop::UnknownCheck { said: "Cause: Unknown rule selector `ZZZ999` in `select` from the CLI".into() }), None),
        ("count", "r", "E711", "", b"[]", "warning: café\n".as_bytes(), Ok(vec![]), Some(16)),
        ("threshold", "r", "C901", "config = 'ruff.toml'\nparams = { max_complexity = 7 }\n", b"[]", b"", Ok(vec![]), Some(2)),
    ];
    for (name, id, check, extra, stdout, stderr, want, chars) in rows {
        let text = format!("version = 1\n[[rule]]\nid = '{id}'\nengine = 'ruff'\ncheck = '{check}'\nfix = 'f'\n{extra}");
        let rule = RuleFile::parse(&text, Path::new(DIR)).unwrap().rules.remove(0);
        let path = PathBuf::from(DIR).join("ruff.toml");
        let settings = ProjectSettings { path: path.clone(), chain: vec![path.clone()], selectors: vec!["F".into()], silencers: vec![] };
        let merge = RuffMerge { settings_win: SettingsWin::Project, tao: vec![], tao_checks: vec!["E7".into()], found: None, settings: vec![(path, Ok(settings))], stripped: vec![] };
        let seen = RefCell::new(None);
        let raw = Cell::new(None);
        let run = |cmd: &Cmd| { *seen.borrow_mut() = Some(cmd.clone()); Ok(Output { code: Some(1), stdout: stdout.to_vec(), stderr: stderr.to_vec() }) };
        let host = Host { run: &run, on_path: &|_| true, raw_chars: &raw, skipped: &Default::default(), base: None, only: &[] };
        assert_eq!(run_ruff_merged(&rule, Path::new(DIR), &host, &merge), want, "{name}");
        if let Some(chars) = chars { assert_eq!(raw.get(), Some(chars), "{name}"); }
        let cmd = seen.into_inner().unwrap();
        if name == "tao" {
            assert_eq!(cmd.args, ["check", "--no-cache", "--output-format", "json", "--isolated", "--select=E7", "."].iter().map(std::ffi::OsString::from).collect::<Vec<_>>());
        }
        if name == "threshold" {
            assert_eq!(cmd.args, ["check", "--no-cache", "--output-format", "json", "--config=/work/project/cap-ruff/ruff.toml", "--select=C901", "--config=lint.mccabe.max-complexity=7", "."].iter().map(std::ffi::OsString::from).collect::<Vec<_>>());
        }
    }
    let rule = RuleFile::parse("version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\n", Path::new(DIR)).unwrap().rules.remove(0);
    let path = PathBuf::from("/repo/ruff.toml");
    let settings = ProjectSettings { path: path.clone(), chain: vec![path.clone()], selectors: vec![], silencers: vec![Silencer { source: SilencerSource::Project, file: None, setting: "ignore".into(), glob: None, selectors: vec!["F401".into()] }] };
    let merge = RuffMerge { settings_win: SettingsWin::Tao, tao: vec![], tao_checks: vec![], found: Some(path.clone()), settings: vec![(path.clone(), Ok(settings))], stripped: vec![(path, Err("disk full".into()))] };
    let run = |_: &Cmd| panic!("stripped copy error: host must not run");
    let host = Host { run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
    assert_eq!(run_ruff_merged(&rule, Path::new(DIR), &host, &merge), Err(Stop::Failed { code: None, stderr: "cannot make the stripped copy of the ruff settings /repo/ruff.toml: disk full".into() }), "stripped copy error");
}

#[test]
fn run_ruff_merged_refuses_unreadable_tao_settings_without_running() {
    let rule = RuleFile::parse("version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\n", Path::new(DIR)).unwrap().rules.remove(0);
    let path = PathBuf::from("/repo/ruff.toml");
    let merge = RuffMerge { settings_win: SettingsWin::Tao, tao: vec![], tao_checks: vec![], found: Some(path.clone()), settings: vec![(path, Err("cannot read the ruff settings /repo/ruff.toml".into()))], stripped: vec![] };
    let run = |_: &Cmd| panic!("unreadable settings: host must not run");
    let host = Host { run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_ruff_merged(&rule, Path::new(DIR), &host, &merge)));
    assert!(matches!(result, Ok(Err(Stop::Failed { code: None, ref stderr })) if stderr == "cannot make the stripped copy of the ruff settings /repo/ruff.toml: cannot read the ruff settings /repo/ruff.toml"), "host ran or wrong stop: {result:?}");
}
