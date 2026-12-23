// codechi:test zit

use super::run_check_savings_tests::{check, checked, printed_body, run, world};
use super::super::CheckWorld;
use crate::app::run_state::run_state;
use crate::args::StateArgs;
use crate::CheckArgs;
use ports::RepoError;
use report::Oid;
use rules::{Engine, RelPath, RuleFile};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Home(PathBuf);
impl Home {
    fn new() -> Self {
        loop {
            let path = std::env::temp_dir().join(format!(
                "cctao-state-link-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("create HOME: {e}"),
            }
        }
    }
}
impl Drop for Home {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

fn three_commits(_: &Path, rev: &str) -> Result<Option<Oid>, RepoError> {
    let hex = match rev { "HEAD" => '1', "HEAD~1" => '2', "HEAD~2" => '3', _ => return Ok(None) };
    Ok(Oid::parse(&hex.to_string().repeat(40)))
}

#[test]
fn linked_config_controls_checks_and_state_show() {
    for (name, config, engine_runs, recording) in [
        ("off", b"state = false\n".as_slice(), 0, false),
        ("on", b"state = true\n".as_slice(), 1, true),
    ] {
        let home = Home::new();
        let outside = Home::new();
        let target = outside.0.join("config.toml");
        let link = home.0.join(".config/cctao/config.toml");
        fs::write(&target, config).unwrap();
        fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();

        let home_path = || Some(home.0.clone());
        let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
            checked(vec![run("q", Engine::Ruff, Some(400))])
        };
        let repo = ports_fakes::FakeRepo::new();
        let files = ports_fakes::FakeFiles::new();
        let clock = ports_fakes::FakeClock::new(1_795_680_000);
        let w = CheckWorld {
            home: &home_path, run_rules: &runs, rev_parse: &three_commits, now: &|| 1_795_680_000,
            build_report: &|r, o, b, n, c| report::build_report_with_no_files_checked(
                r, o, b, n, c, &report::ReportPorts { repo: &repo, files: &files, clock: &clock },
            ),
            ..world()
        };
        let (code, json, err) = check(&CheckArgs { json: true, ..CheckArgs::default() }, &w);
        assert_eq!((code, err.as_str()), (0, ""), "{name}");
        let (_, saved) = printed_body(&json);
        assert_eq!(saved["engine_runs"], engine_runs, "{name}");
        assert_eq!(home.0.join(".local/state/cctao").exists(), recording, "{name}");

        let (code, text, err) = check(&CheckArgs::default(), &w);
        assert_eq!((code, err.as_str()), (0, ""), "{name}");
        assert_eq!(text.contains("tokens saved"), recording, "{name}: {text}");
        assert_eq!(home.0.join(".local/state/cctao").exists(), recording, "{name}");

        if !recording {
            let (mut out, mut err) = (Vec::new(), Vec::new());
            assert_eq!(run_state(&StateArgs::Show { json: false }, Some(&home.0), &host::Disk, &mut out, &mut err), 0);
            assert!(err.is_empty(), "{err:?}");
            let text = String::from_utf8(out).unwrap();
            assert!(text.contains("recording: off"), "{text}");
            let config_line = text.lines().find(|line| line.contains("config:")).unwrap();
            assert!(config_line.contains(link.to_str().unwrap()), "{config_line}");
            assert!(!config_line.contains(target.to_str().unwrap()), "{config_line}");
        }
        assert_eq!(fs::read(&target).unwrap(), config, "{name}");
        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "{name}");
    }
}
