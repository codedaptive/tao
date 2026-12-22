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
