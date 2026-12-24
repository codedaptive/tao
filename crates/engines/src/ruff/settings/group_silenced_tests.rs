// codechi:test zut
use super::{group_silenced, RuffMerge};
use crate::host::Host;
use rules::SettingsWin;
use std::path::Path;

#[test]
fn group_silenced_refuses_settings_not_read_in_this_check() {
    let merge = RuffMerge {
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
        base: None,
        only: &[],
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
}

#[cfg(windows)]
#[test]
fn group_silenced_refuses_cross_drive_globs_without_running() {
    use super::{ProjectSettings, Silencer, SilencerSource};
    use std::path::PathBuf;

    let path = PathBuf::from(r"D:\cfg\ruff.toml");
    let settings = ProjectSettings { path: path.clone(), chain: vec![path.clone()], selectors: vec![], silencers: vec![] };
    let merge = RuffMerge {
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
        base: None,
        only: &[],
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
    let merge = RuffMerge {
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
        base: None,
        only: &[],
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
