// codechi:test zut
use super::{run_ruff_merged, ProjectSettings, RuffMerge, Silencer, SilencerSource};
use crate::host::Host;
use crate::types::{Hit, Stop};
use procio::{Cmd, Output, ProcError};
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use rules::{Engine, RelPath, Rule, RuleFile, SettingsWin};
use std::ffi::OsString;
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
        let merge = RuffMerge { texts: vec![], unreadable: vec![], settings_win: SettingsWin::Project, tao: vec![], tao_checks: vec!["E7".into()], found: None, settings: vec![(path, Ok(settings))], stripped: vec![] };
        let seen = RefCell::new(None);
        let raw = Cell::new(None);
        let run = |cmd: &Cmd| { *seen.borrow_mut() = Some(cmd.clone()); Ok(Output { code: Some(1), stdout: stdout.to_vec(), stderr: stderr.to_vec() }) };
        let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &|_| true, raw_chars: &raw, skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
        assert_eq!(run_ruff_merged(&rule, Path::new(DIR), &host, &merge), want, "{name}");
        if let Some(chars) = chars { assert_eq!(raw.get(), Some(chars), "{name}"); }
        let cmd = seen.into_inner().unwrap();
        if name == "tao" {
            assert_eq!(cmd.args, ["check", "--no-cache", "--output-format", "json", "--ignore-noqa", "--isolated", "--select=E7", "."].iter().map(std::ffi::OsString::from).collect::<Vec<_>>());
        }
        if name == "threshold" {
            assert_eq!(cmd.args, ["check", "--no-cache", "--output-format", "json", "--ignore-noqa", &format!("--config={}", Path::new(std::path::MAIN_SEPARATOR_STR).join("work").join("project").join("cap-ruff").join("ruff.toml").display()), "--select=C901", "--config=lint.mccabe.max-complexity=7", "."].iter().map(std::ffi::OsString::from).collect::<Vec<_>>());
        }
    }
    let rule = RuleFile::parse("version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\n", Path::new(DIR)).unwrap().rules.remove(0);
    let path = PathBuf::from("/repo/ruff.toml");
    let settings = ProjectSettings { path: path.clone(), chain: vec![path.clone()], selectors: vec![], silencers: vec![Silencer { source: SilencerSource::Project, file: None, setting: "ignore".into(), glob: None, selectors: vec!["F401".into()] }] };
    let merge = RuffMerge { texts: vec![], unreadable: vec![], settings_win: SettingsWin::Tao, tao: vec![], tao_checks: vec![], found: Some(path.clone()), settings: vec![(path.clone(), Ok(settings))], stripped: vec![(path, Err("disk full".into()))] };
    let run = |_: &Cmd| panic!("stripped copy error: host must not run");
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    assert_eq!(run_ruff_merged(&rule, Path::new(DIR), &host, &merge), Err(Stop::Failed { code: None, stderr: "cannot make the stripped copy of the ruff settings /repo/ruff.toml: disk full".into() }), "stripped copy error");
}

#[test]
fn run_ruff_merged_refuses_a_tao_settings_error_without_an_unreadable_entry_without_running() {
    let rule = RuleFile::parse("version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\n", Path::new(DIR)).unwrap().rules.remove(0);
    let path = PathBuf::from("/repo/ruff.toml");
    let merge = RuffMerge { texts: vec![], unreadable: vec![], settings_win: SettingsWin::Tao, tao: vec![], tao_checks: vec![], found: Some(path.clone()), settings: vec![(path, Err("cannot read the ruff settings /repo/ruff.toml".into()))], stripped: vec![] };
    let run = |_: &Cmd| panic!("settings error: host must not run");
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_ruff_merged(&rule, Path::new(DIR), &host, &merge)));
    assert!(matches!(result, Ok(Err(Stop::Failed { code: None, ref stderr })) if stderr == "cannot make the stripped copy of the ruff settings /repo/ruff.toml: cannot read the ruff settings /repo/ruff.toml"), "host ran or wrong stop: {result:?}");
}

#[test]
fn run_ruff_merged_refuses_unreadable_project_settings_without_running() {
    let path = PathBuf::from(DIR).join("ruff.toml");
    for (name, unreadable, expected) in [
        ("read error", Some("/work/project/cap-ruff/ruff.toml: cctao cannot read it: permission denied; exceptions go in the rule file"), false),
        ("not UTF-8", Some("/work/project/cap-ruff/ruff.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"), false),
        ("already read", None, true),
    ] {
        let mut files = FakeFiles::new();
        for n in 1..=8 {
            files = files.with_failing_call(FilesOp::ReadBytes, n, FileError::Other("unexpected read".into()))
                .with_failing_call(FilesOp::ReadText, n, FileError::Other("unexpected read".into()));
        }
        let rule = RuleFile::parse(NO_CONFIG, Path::new(DIR)).unwrap().rules.remove(0);
        let settings = ProjectSettings { path: path.clone(), chain: vec![path.clone()], selectors: vec![], silencers: vec![] };
        let merge = RuffMerge {
            settings_win: SettingsWin::Project, tao: vec![], tao_checks: vec![], found: Some(path.clone()),
            settings: vec![(path.clone(), if unreadable.is_some() { Err("cannot read the ruff settings".into()) } else { Ok(settings) })],
            texts: vec![], unreadable: unreadable.into_iter().map(|why| (path.clone(), why.into())).collect(), stripped: vec![],
        };
        let runs = Cell::new(0);
        let run = |_: &Cmd| { runs.set(runs.get() + 1); Ok(Output { code: Some(0), stdout: b"[]".to_vec(), stderr: vec![] }) };
        let host = Host {
            ports: crate::EnginePorts { files: &files, ..crate::fake_ports::fake_ports() },
            run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
        };
        let result = run_ruff_merged(&rule, Path::new(DIR), &host, &merge);
        let want = match unreadable { Some(why) => Err(Stop::Failed { code: None, stderr: why.into() }), None => Ok(vec![]) };
        assert_eq!(result, want, "{name}");
        assert_eq!(runs.get(), usize::from(expected), "{name}");
    }
}

#[cfg(windows)]
#[test]
fn run_ruff_merged_refuses_cross_drive_globs_without_running() {
    let folder = Path::new(r"C:\repo");
    let text = "version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'F401'\nfix = 'f'\n";
    let rule = RuleFile::parse(text, folder).unwrap().rules.remove(0);
    let path = PathBuf::from(r"D:\cfg\ruff.toml");
    let settings = ProjectSettings { path: path.clone(), chain: vec![path.clone()], selectors: vec![], silencers: vec![] };
    let merge = RuffMerge { texts: vec![], unreadable: vec![],
        found: Some(path.clone()),
        settings: vec![(path, Ok(settings))],
        tao: vec![Silencer {
            source: SilencerSource::Tao,
            file: None,
            setting: "per_file_ignores".into(),
            glob: Some("tests/*".into()),
            selectors: vec!["F401".into()],
        }],
        ..no_settings()
    };
    let run = |_: &Cmd| panic!("cross-drive glob: host must not run");
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_ruff_merged(&rule, folder, &host, &merge)));
    assert!(
        matches!(result, Ok(Err(Stop::Failed { code: None, ref stderr }))
            if stderr == r#"cannot rewrite per_file_ignores glob "tests/*" from C:\repo to D:\cfg: they are on different drives or shares"#),
        "host ran or wrong stop: {result:?}"
    );
}

#[cfg(windows)]
#[test]
fn run_ruff_merged_runs_cross_drive_with_slashless_globs_from_the_absolute_base() {
    let folder = Path::new(r"C:\repo");
    let text = "version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'F401'\nfix = 'f'\n";
    let rule = RuleFile::parse(text, folder).unwrap().rules.remove(0);
    let path = PathBuf::from(r"D:\cfg\ruff.toml");
    let settings = ProjectSettings { path: path.clone(), chain: vec![path.clone()], selectors: vec![], silencers: vec![] };
    let merge = RuffMerge { texts: vec![], unreadable: vec![],
        found: Some(path.clone()),
        settings: vec![(path, Ok(settings))],
        tao: vec![Silencer {
            source: SilencerSource::Tao,
            file: None,
            setting: "per_file_ignores".into(),
            glob: Some("*.pyi".into()),
            selectors: vec!["F401".into()],
        }],
        ..no_settings()
    };
    let seen = RefCell::new(None);
    let run = |cmd: &Cmd| {
        *seen.borrow_mut() = Some(cmd.clone());
        Ok(Output { code: Some(0), stdout: b"[]".to_vec(), stderr: vec![] })
    };
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    assert_eq!(run_ruff_merged(&rule, folder, &host, &merge), Ok(vec![]));
    let cmd = seen.into_inner().expect("ruff must run for a slashless glob");
    assert_eq!(cmd.cwd, Some(PathBuf::from(r"D:\cfg")));
    assert_eq!(cmd.args, [
        "check",
        "--no-cache",
        "--output-format",
        "json",
        "--ignore-noqa",
        r"--config=D:\cfg\ruff.toml",
        "--select=F401",
        r#"--config=lint.extend-per-file-ignores = {"*.pyi" = ["F401"]}"#,
        r"C:\repo",
    ].map(OsString::from));
}

fn no_settings() -> RuffMerge<'static> {
    RuffMerge { texts: vec![], unreadable: vec![],
        settings_win: SettingsWin::Project,
        found: None,
        settings: vec![],
        stripped: vec![],
        tao: vec![],
        tao_checks: vec![],
    }
}

pub(crate) fn hits_without_settings(rule: &Rule, folder: Result<&Path, &Stop>, host: &Host) -> Result<Vec<Hit>, Stop> {
    match rule.engine {
        Engine::Ruff => {
            let folder = crate::flow_ready::flow_ready(rule, folder, host, &[], &|dir| crate::shellcheck::shell_files(dir, host.ports))?;
            run_ruff_merged(rule, folder, host, &no_settings())
        }
        _ => crate::engine_hits::engine_hits(rule, folder, host, &[]),
    }
}

const WITH_CONFIG: &str =
    "version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\nconfig = 'ruff.toml'\n";
const NO_CONFIG: &str = "version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\n";

fn run_rule(text: &str, answer: impl Fn() -> Result<Output, ProcError>) -> (Result<Vec<Hit>, Stop>, Option<Cmd>) {
    let file = RuleFile::parse(text, Path::new(DIR)).unwrap();
    let seen = RefCell::new(None);
    let run = |cmd: &Cmd| {
        *seen.borrow_mut() = Some(cmd.clone());
        answer()
    };
    let on_path = |_: &str| -> bool { panic!("ruff's run looks nothing up on PATH") };
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &on_path, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    let got = run_ruff_merged(&file.rules[0], Path::new(DIR), &host, &no_settings());
    (got, seen.into_inner())
}

fn run_counted(
    text: &str,
    answer: impl Fn() -> Result<Output, ProcError>,
) -> (Result<Vec<Hit>, Stop>, Option<usize>, usize) {
    let file = RuleFile::parse(text, Path::new(DIR)).unwrap();
    let runs = Cell::new(0);
    let run = |_: &Cmd| {
        runs.set(runs.get() + 1);
        answer()
    };
    let on_path = |_: &str| -> bool { panic!("ruff's run looks nothing up on PATH") };
    let raw_chars = Cell::new(None);
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &on_path, raw_chars: &raw_chars, skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    let got = run_ruff_merged(&file.rules[0], Path::new(DIR), &host, &no_settings());
    (got, raw_chars.get(), runs.get())
}

fn captured() -> Result<Output, ProcError> {
    let stdout = include_bytes!("fixtures/e711_and_f401.json").to_vec();
    Ok(Output { code: Some(1), stdout, stderr: Vec::new() })
}

fn os(items: &[&str]) -> Vec<OsString> {
    items.iter().map(OsString::from).collect()
}

#[test]
fn the_rules_config_is_passed_and_ruff_runs_in_the_folder() {
    let cmd = run_rule(WITH_CONFIG, captured).1.unwrap();
    assert_eq!(cmd.args, os(&["check", "--no-cache", "--output-format", "json", "--ignore-noqa", "--select=E711", &format!("--config={}", Path::new(std::path::MAIN_SEPARATOR_STR).join("work").join("project").join("cap-ruff").join("ruff.toml").display()), "."]));
    assert_eq!(cmd.cwd, Some(PathBuf::from(DIR)));
}

#[test]
fn an_unknown_selector_in_the_config_is_failed_not_blamed_on_the_check() {
    let stderr = "ruff failed\n  Cause: Unknown rule selector `QQQ1` in `lint.select` in ruff.toml\n";
    let (got, _) = run_rule(WITH_CONFIG, || {
        Ok(Output { code: Some(2), stdout: Vec::new(), stderr: stderr.as_bytes().to_vec() })
    });
    assert_eq!(got, Err(Stop::Failed { code: Some(2), stderr: stderr.to_string() }));
}

#[test]
fn ruff_not_found_is_not_available() {
    let (got, _) = run_rule(NO_CONFIG, || Err(ProcError::NotFound { program: "ruff".into() }));
    assert_eq!(got, Err(Stop::NotOnPath { program: "ruff".to_string() }));
}

#[test]
fn a_run_failed_on_its_output_still_counts() {
    let (got, chars, _) = run_counted(NO_CONFIG, || {
        Ok(Output { code: Some(2), stdout: b"garbage".to_vec(), stderr: b"ruff failed: bad config".to_vec() })
    });
    assert_eq!(got, Err(Stop::Failed { code: Some(2), stderr: "ruff failed: bad config".to_string() }));
    assert_eq!(chars, Some(30));
}

#[test]
fn ruff_not_found_counts_nothing() {
    let (_, chars, _) = run_counted(NO_CONFIG, || Err(ProcError::NotFound { program: "ruff".into() }));
    assert_eq!(chars, None);
}

#[test]
fn a_rule_with_an_unknown_param_is_failed_naming_max_complexity_and_nothing_runs() {
    let rules = format!("{NO_CONFIG}params = {{ select = \"E\" }}\n");
    let (got, chars, runs) = run_counted(&rules, captured);
    let stderr =
        "ruff param select: a ruff rule reads only the `max_complexity`, `ignore`, `per_file_ignores` param".into();
    assert_eq!(got, Err(Stop::Failed { code: None, stderr }));
    assert_eq!((chars, runs), (None, 0));
}

#[test]
fn an_unknown_param_foo_is_failed_and_nothing_runs() {
    let rules = format!("{NO_CONFIG}params = {{ foo = 1 }}\n");
    let (got, seen) = run_rule(&rules, captured);
    let stderr =
        "ruff param foo: a ruff rule reads only the `max_complexity`, `ignore`, `per_file_ignores` param".into();
    assert_eq!(got, Err(Stop::Failed { code: None, stderr }));
    assert!(seen.is_none());
}

#[test]
fn max_complexity_on_c901_runs_once_with_the_inline_threshold_config_before_the_folder() {
    let rules = format!("{}params = {{ max_complexity = 7 }}\n", NO_CONFIG.replace("E711", "C901"));
    let (_, _, runs) = run_counted(&rules, || Ok(Output { code: Some(0), stdout: b"[]".to_vec(), stderr: Vec::new() }));
    assert_eq!(runs, 1);
    let cmd = run_rule(&rules, captured).1.unwrap();
    assert_eq!(
        cmd.args,
        os(&[
            "check",
            "--no-cache",
            "--output-format",
            "json",
            "--ignore-noqa",
            "--isolated",
            "--select=C901",
            "--config=lint.mccabe.max-complexity=7",
            "."
        ])
    );
    assert!(cmd.env.is_empty(), "{:?}", cmd.env);
}

#[test]
fn max_complexity_comes_after_the_rules_config_so_it_wins_over_the_same_key() {
    let rules = format!("{}params = {{ max_complexity = 7 }}\n", WITH_CONFIG.replace("E711", "C901"));
    let cmd = run_rule(&rules, captured).1.unwrap();
    assert_eq!(
        cmd.args,
        os(&[
            "check",
            "--no-cache",
            "--output-format",
            "json",
            "--ignore-noqa",
            "--select=C901",
            &format!("--config={}", Path::new(std::path::MAIN_SEPARATOR_STR).join("work").join("project").join("cap-ruff").join("ruff.toml").display()),
            "--config=lint.mccabe.max-complexity=7",
            "."
        ])
    );
}

#[test]
fn max_complexity_on_another_check_is_failed_and_nothing_runs() {
    let rules = format!("{NO_CONFIG}params = {{ max_complexity = 7 }}\n");
    let (got, seen) = run_rule(&rules, captured);
    let stderr =
        "ruff param max_complexity: read only with check `C901`".to_string();
    assert_eq!(got, Err(Stop::Failed { code: None, stderr }));
    assert!(seen.is_none());
}

#[test]
fn max_complexity_outside_1_to_1000_is_failed_and_nothing_runs() {
    let c901 = NO_CONFIG.replace("E711", "C901");
    for n in ["0", "1001", "-3", "2.5", "\"7\""] {
        let (got, seen) = run_rule(&format!("{c901}params = {{ max_complexity = {n} }}\n"), captured);
        let stderr =
        "ruff param max_complexity: must be a whole number from 1 to 1000".to_string();
        assert_eq!(got, Err(Stop::Failed { code: None, stderr }), "max_complexity = {n}");
        assert!(seen.is_none(), "max_complexity = {n}");
    }
}

#[test]
fn max_complexity_at_1_and_1000_runs() {
    let c901 = NO_CONFIG.replace("E711", "C901");
    for (n, arg) in [
        ("1", "--config=lint.mccabe.max-complexity=1"),
        ("1000", "--config=lint.mccabe.max-complexity=1000"),
    ] {
        let cmd = run_rule(&format!("{c901}params = {{ max_complexity = {n} }}\n"), captured).1.unwrap();
        assert_eq!(cmd.args[cmd.args.len() - 2], OsString::from(arg));
    }
}

#[test]
fn run_ruff_merged_keeps_target_batch_order() {
    let case = "two 17,000-character folder names exceed 32,767";
    let names = ["z".repeat(17_000), "a".repeat(17_000)];
    let only = names.each_ref().map(|name| RelPath::new(&format!("{name}/main.py")));
    let seen = RefCell::new(Vec::new());
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &|cmd| {
            let index = seen.borrow().len();
            seen.borrow_mut().push(cmd.args[8..].to_vec());
            let report = serde_json::json!([{"code": "E711", "filename": only[index].as_str(),
                "location": {"row": 3, "column": 4}, "message": (["first", "second"][index])}]);
            Ok(Output { code: Some(1), stdout: report.to_string().into_bytes(), stderr: vec![] })
        },
        on_path: &|_| false, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &only, settings: &[],
    };
    let rule = RuleFile::parse(NO_CONFIG, Path::new(DIR)).unwrap().rules.remove(0);
    let hits = run_ruff_merged(&rule, Path::new(DIR), &host, &no_settings()).unwrap();
    assert_eq!(seen.into_inner(), names.map(|name| vec![OsString::from(format!("./{name}"))]), "{case}");
    assert_eq!(hits, vec![
        Hit { path: only[0].clone(), line: Some(3), col: Some(4), what: "first".into() },
        Hit { path: only[1].clone(), line: Some(3), col: Some(4), what: "second".into() },
    ], "{case}");
}
