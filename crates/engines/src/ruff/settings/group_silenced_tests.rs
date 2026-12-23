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
