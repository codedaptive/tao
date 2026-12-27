// codechi:test zut
use super::{group_silenced, RuffMerge};
use crate::host::Host;
use rules::SettingsWin;
use std::path::Path;

#[test]
fn group_silenced_refuses_settings_not_read_in_this_check() {
    let mut merge = RuffMerge { texts: vec![], unreadable: vec![],
        settings_win: SettingsWin::Project,
        found: None,
        settings: vec![],
        stripped: vec![],
        tao: vec![],
        tao_checks: vec![],
    };
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &|_| panic!("ruff must not run"),
        on_path: &|_| true,
        raw_chars: &Default::default(),
        skipped: &Default::default(),
        uncertain: &Default::default(),
        base: None,
        only: &[],
        settings: &[],
    };
    let result = group_silenced(
        Some(Path::new("/repo/ruff.toml")),
        &[],
        Path::new("/repo"),
        &[],
        &merge,
        Path::new("/repo/tao.toml"),
        &host,
    );
    assert_eq!(result.err().as_deref(), Some("the ruff settings /repo/ruff.toml were not read in this check"));
    let path = Path::new("/repo/ruff.toml");
    let folder = Path::new("/repo");
    let rule = rules::Rule::new("r", rules::Engine::Ruff, "F401");
    let evaluate = |merge: &RuffMerge| {
        group_silenced(Some(path), &[(&rule, &[])], folder, &[], merge, Path::new("/repo/tao.toml"), &host)
    };
    merge.settings.push((path.into(), Err("invalid settings".into())));
    assert_eq!(evaluate(&merge), Err("invalid settings".into()));
    merge.unreadable.push((path.into(), "bare unreadable reason".into()));
    assert_eq!(evaluate(&merge), Err("bare unreadable reason".into()));
    merge.unreadable.clear();
    let mut settings = super::ProjectSettings {
        path: path.into(), chain: vec![path.into()], selectors: vec![], silencers: vec![],
    };
    merge.settings[0].1 = Ok(settings.clone());
    assert_eq!(evaluate(&merge), Ok(vec![]));
    settings.silencers.push(super::Silencer {
        source: super::SilencerSource::Project, file: Some(path.into()), setting: "ignore".into(),
        glob: None, selectors: vec!["F401".into()],
    });
    merge.settings[0].1 = Ok(settings);
    assert_eq!(evaluate(&merge), Err("cannot make the stripped copy of the ruff settings /repo/ruff.toml: the ruff settings /repo/ruff.toml were not read in this check".into()));
}

#[cfg(windows)]
#[test]
fn group_silenced_refuses_cross_drive_globs_without_running() {
    use super::{ProjectSettings, Silencer, SilencerSource};
    use std::path::PathBuf;

    let path = PathBuf::from(r"D:\cfg\ruff.toml");
    let settings = ProjectSettings {
        path: path.clone(), chain: vec![path.clone()], selectors: vec![],
        silencers: vec![Silencer {
            source: SilencerSource::Project, file: Some(path.clone()), setting: "ignore".into(),
            glob: None, selectors: vec!["E501".into()],
        }],
    };
    let merge = RuffMerge { texts: vec![], unreadable: vec![],
        settings_win: SettingsWin::Project,
        found: Some(path.clone()),
        settings: vec![(path.clone(), Ok(settings))],
        stripped: vec![],
        tao: vec![Silencer {
            source: SilencerSource::Tao,
            file: None,
            setting: "per_file_ignores".into(),
            glob: Some("tests/*".into()),
            selectors: vec!["F401".into()],
        }],
        tao_checks: vec![],
    };
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &|_| panic!("ruff must not run"),
        on_path: &|_| true,
        raw_chars: &Default::default(),
        skipped: &Default::default(),
        uncertain: &Default::default(),
        base: None,
        only: &[],
        settings: &[],
    };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        group_silenced(Some(&path), &[], Path::new(r"C:\repo"), &[], &merge, Path::new(r"C:\repo\tao.toml"), &host)
    }));
    assert!(
        matches!(result, Ok(Err(ref why))
            if why == r#"cannot rewrite per_file_ignores glob "tests/*" from C:\repo to D:\cfg: they are on different drives or shares"#),
        "host ran or wrong refusal: {result:?}"
    );
}

#[test]
fn group_silenced_rebases_only_the_tao_glob() {
    use super::{project_settings_of, SettingsSilenced, Silencer, SilencerSource};
    use ports::{Cmd, Files, Output};
    use ports_fakes::FakeFiles;
    use rules::RuleFile;
    use std::cell::RefCell;

    let folder = Path::new("/repo");
    let path = Path::new("/repo/sub/ruff.toml");
    let files = FakeFiles::new().with_file(path, "[lint]\nper-file-ignores = { 'tests/*' = ['F401'] }");
    let settings = project_settings_of(path, &|file| files.read_text(file)).unwrap();
    let merge = RuffMerge { texts: vec![(path.into(), "[lint]\nper-file-ignores = { 'tests/*' = ['F401'] }".into())], unreadable: vec![],
        settings_win: SettingsWin::Project,
        found: Some(path.into()),
        settings: vec![(path.into(), Ok(settings))],
        stripped: vec![],
        tao: vec![Silencer {
            source: SilencerSource::Tao,
            file: None,
            setting: "per_file_ignores".into(),
            glob: Some("tests/*".into()),
            selectors: vec!["F401".into()],
        }],
        tao_checks: vec!["F401".into()],
    };
    let text = "version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'F401'\nfix = 'f'\n";
    let rule = RuleFile::parse(text, folder).unwrap().rules.remove(0);
    let project_arg = r#"--config=lint.per-file-ignores = {"tests/*" = ["ALL"]}"#;
    let tao_arg = r#"--config=lint.per-file-ignores = {"../tests/*" = ["ALL"]}"#;
    let project_hit = r#"{"code":"F401","filename":"tests/a.py","location":{"row":1,"column":8},"message":"unused import"}"#;
    let tao_hit = r#"{"code":"F401","filename":"../tests/b.py","location":{"row":1,"column":8},"message":"unused import"}"#;
    let commands = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        commands.borrow_mut().push(cmd.clone());
        let stdout = if cmd.args.iter().any(|arg| arg == project_arg) {
            format!("[{tao_hit}]")
        } else if cmd.args.iter().any(|arg| arg == tao_arg) {
            format!("[{project_hit}]")
        } else {
            format!("[{project_hit},{tao_hit}]")
        };
        Ok(Output { code: Some(1), stdout: stdout.into_bytes(), stderr: vec![] })
    };
    let host = Host {
        ports: crate::EnginePorts { files: &files, ..crate::fake_ports::fake_ports() },
        run: &run,
        on_path: &|_| true,
        raw_chars: &Default::default(),
        skipped: &Default::default(),
        uncertain: &Default::default(),
        base: None,
        only: &[],
        settings: &[],
    };
    let entries = group_silenced(Some(path), &[(&rule, &[])], folder, &[], &merge, Path::new("/repo/tao.toml"), &host).unwrap();
    assert_eq!(entries, vec![
        SettingsSilenced {
            source: SilencerSource::Project, file: "/repo/sub/ruff.toml".into(),
            setting: "lint.per-file-ignores".into(), entry: "tests/*".into(), rule: "r".into(), silenced: 1,
        },
        SettingsSilenced {
            source: SilencerSource::Tao, file: "/repo/tao.toml".into(),
            setting: "per_file_ignores".into(), entry: "tests/*".into(), rule: "r".into(), silenced: 1,
        },
    ]);
    let commands = commands.into_inner();
    assert_eq!(commands.len(), 3);
    for (cmd, expected) in [(&commands[1], project_arg), (&commands[2], tao_arg)] {
        assert_eq!(cmd.cwd.as_deref(), Some(Path::new("/repo/sub")));
        assert!(cmd.args.iter().any(|arg| arg == expected), "{cmd:?}");
    }
}

#[test]
fn group_silenced_counts_only_nonzero_entries_per_rule_without_project_settings() {
    use super::{SettingsSilenced, Silencer, SilencerSource};
    use rules::{Engine, Rule};
    let folder = Path::new("/repo");
    let first = Rule::new("first", Engine::Ruff, "F");
    let second = Rule::new("second", Engine::Ruff, "F401");
    let merge = RuffMerge { texts: vec![], unreadable: vec![],
        settings_win: SettingsWin::Tao, settings: vec![], stripped: vec![], found: None, tao_checks: vec![],
        tao: ["F", "E501"].map(|code| Silencer {
            source: SilencerSource::Tao, file: None, setting: "ignore".into(), glob: None, selectors: vec![code.into()],
        }).to_vec(),
    };
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &|cmd| {
            assert!(cmd.args.iter().any(|arg| arg == "--isolated"));
            Ok(ports::Output { code: Some(1), stderr: vec![], stdout: br#"[
                {"code":"F401","filename":"a.py","location":{"row":1,"column":1},"message":"unused"},
                {"code":"F821","filename":"b.py","location":{"row":2,"column":1},"message":"undefined"}
            ]"#.to_vec() })
        },
        on_path: &|_| true, raw_chars: &Default::default(), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let file = Path::new("/repo/tao.toml");
    let got = group_silenced(None, &[(&first, &[]), (&second, &[])], folder, &[], &merge, file, &host);
    let entry = SettingsSilenced {
        source: SilencerSource::Tao, file: file.into(), setting: "ignore".into(), entry: "F".into(),
        rule: "first".into(), silenced: 2,
    };
    assert_eq!(got, Ok(vec![entry.clone(), SettingsSilenced { rule: "second".into(), silenced: 1, ..entry }]));
}

#[test]
fn group_silenced_reports_the_run_or_first_glob_failure() {
    use super::{Silencer, SilencerSource};
    let folder = Path::new("/repo");
    let rule = rules::Rule::new("r", rules::Engine::Ruff, "F401");
    let merge = RuffMerge { texts: vec![], unreadable: vec![],
        settings_win: SettingsWin::Tao, settings: vec![], stripped: vec![], found: None, tao_checks: vec![],
        tao: ["a/*", "b/*"].map(|glob| Silencer {
            source: SilencerSource::Tao, file: None, setting: "per_file_ignores".into(),
            glob: Some(glob.into()), selectors: vec!["F401".into()],
        }).to_vec(),
    };
    for (mode, reason) in [("missing", "ruff not found on PATH"), ("bad", "ruff printed no JSON findings: invalid"),
        ("glob", "ruff printed no JSON findings: first")] {
        let host = Host {
            ports: crate::fake_ports::fake_ports(),
            run: &|cmd| {
                let text = match mode {
                    "missing" => return Err(ports::ProcError::NotFound { program: cmd.program.clone() }),
                    "bad" => "invalid",
                    _ if cmd.args.iter().any(|arg| arg.to_string_lossy().contains("a/*")) => "first",
                    _ if cmd.args.iter().any(|arg| arg.to_string_lossy().contains("b/*")) => "second",
                    _ => r#"[{"code":"F401","filename":"a.py","location":{"row":1,"column":1},"message":"unused"}]"#,
                };
                Ok(ports::Output { code: Some(1), stdout: text.as_bytes().to_vec(), stderr: vec![] })
            },
            on_path: &|_| true, raw_chars: &Default::default(), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
        };
        let got = group_silenced(None, &[(&rule, &[])], folder, &[], &merge, Path::new("/repo/tao.toml"), &host);
        assert_eq!(got, Err(reason.into()), "{mode}");
    }
}
