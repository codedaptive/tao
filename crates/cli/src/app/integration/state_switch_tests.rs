// codechi:test zit

use super::run_check_savings_tests::{check, checked, printed_body, world};
use super::super::CheckWorld;
use crate::app::run_state::run_state;
use crate::args::StateArgs;
use crate::CheckArgs;
use ports::RepoError;
use report::Oid;
use rules::{Engine, Finding, Kind, RelPath, RuleFile, RuleOutcome, Severity};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Home(PathBuf);
impl Home {
    fn new() -> Self {
        loop {
            let path = std::env::temp_dir().join(format!("cctao-state-switch-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("create HOME: {e}"),
            }
        }
    }
    fn config(&self, text: &str) -> PathBuf {
        let path = self.0.join(".config").join("cctao").join("config.toml");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }
}
impl Drop for Home {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

fn set(home: &Path, on: bool) -> (u8, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_state(&StateArgs::Set { on }, Some(home), &host::Disk, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

fn three_commits(_: &Path, rev: &str) -> Result<Option<Oid>, RepoError> {
    let hex = match rev { "HEAD" => '1', "HEAD~1" => '2', "HEAD~2" => '3', _ => return Ok(None) };
    Ok(Oid::parse(&hex.to_string().repeat(40)))
}

#[test]
fn state_off_suppresses_recording_without_changing_findings_or_exit() {
    let off = Home::new();
    let on = Home::new();
    let folder = Home::new();
    fs::write(folder.0.join("a.py"), "import os\n").unwrap();
    assert_eq!(set(&off.0, false), (0, format!("recording off: cctao check writes nothing under {}\n", off.0.join(".local").join("state").join("cctao").display()), String::new()));
    let read = |_: &Path| Ok(RuleFile::parse("version = 1\n[[rule]]\nid = \"q\"\nengine = \"ruff\"\ncheck = \"F401\"\nfix = \"Remove import.\"\n", &folder.0).unwrap());
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
        checked(vec![engines::RuleRun::new("q".into(), Engine::Ruff, RuleOutcome::Findings(vec![Finding::new(
            "q", (Engine::Ruff, Kind::Quality, Severity::Error),
            RelPath::new("a.py"), Some(1), None,
            "Unused import", "Remove import.",
        )]), Some(400)).with_files(vec![RelPath::new("a.py")]).with_reads(vec![])])
    };
    let off_home = || Some(off.0.clone());
    let on_home = || Some(on.0.clone());
    let repo = ports_fakes::FakeRepo::new();
    let files = ports_fakes::FakeFiles::new();
    let clock = ports_fakes::FakeClock::new(1_795_680_000);
    let w = CheckWorld {
        home: &off_home, read: &read, run_rules: &runs, rev_parse: &three_commits, now: &|| 1_795_680_000,
        build_report: &|r, o, b, n, c| report::build_report_with_no_files_checked(
            r, o, b, n, c, &report::ReportPorts { repo: &repo, files: &files, clock: &clock },
        ),
        ..world()
    };
    let args = CheckArgs { json: true, ..CheckArgs::default() };
    let (off_code, off_out, off_err) = check(&args, &w);
    assert!(!off.0.join(".local/state/cctao").exists());
    let (on_code, on_out, on_err) = check(&args, &CheckWorld { home: &on_home, ..w });
    assert_eq!((off_code, on_code, off_err.as_str(), on_err.as_str()), (1, 1, "", ""));
    let (off_body, off_saved) = printed_body(&off_out);
    let (on_body, on_saved) = printed_body(&on_out);
    let off_report: serde_json::Value = serde_json::from_str(&off_body).unwrap();
    let on_report: serde_json::Value = serde_json::from_str(&on_body).unwrap();
    assert_eq!(off_report, on_report);
    assert_eq!(off_report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(off_saved["engine_runs"], 0);
    assert_eq!(off_saved["baseline_chars"], 0);
    assert!(off_saved["counted"].as_array().unwrap().iter().all(|item| item["chars"] == 0));
    assert_eq!(on_saved["engine_runs"], 1);
    assert!(on.0.join(".local/state/cctao/savings.jsonl").is_file());
    assert!(on.0.join(".local/state/cctao/sessions/test-session.keys").is_file());
    assert!(on.0.join(".local/state/cctao/telemetry/3333333333333333333333333333333333333333.jsonl").is_file());
    assert_eq!(set(&off.0, true), (0, "recording on\n".into(), String::new()));
}

#[test]
fn state_switch_preserves_config_bytes_except_the_state_value() {
    for (name, input, after_on, after_off) in [
        ("insert before table", "# first\nsavings_line = false  # quiet\n\n[later]\nvalue = 2\n", "state = true\n# first\nsavings_line = false  # quiet\n\n[later]\nvalue = 2\n", "state = false\n# first\nsavings_line = false  # quiet\n\n[later]\nvalue = 2\n"),
        ("preserve spacing", "  state = true   # keep\nsavings_line = false\n", "  state = true   # keep\nsavings_line = false\n", "  state = false   # keep\nsavings_line = false\n"),
    ] {
        let home = Home::new();
        let path = home.config(input);
        assert_eq!(set(&home.0, true), (0, "recording on\n".into(), String::new()), "{name}");
        assert_eq!(fs::read_to_string(&path).unwrap(), after_on, "{name}");
        let (code, _, err) = set(&home.0, false);
        assert_eq!((code, err.as_str()), (0, ""), "{name}");
        assert_eq!(fs::read_to_string(path).unwrap(), after_off, "{name}");
    }
}

#[test]
fn state_switch_updates_selected_canonical_without_changing_legacy() {
    let home = Home::new();
    let canonical = home.0.join(".code-chi/cctao.toml");
    fs::create_dir_all(canonical.parent().unwrap()).unwrap();
    let original = "# keep\nstate = true  # recording\nsavings_line = false\n";
    fs::write(&canonical, original).unwrap();
    let legacy = home.config("state = true\n# legacy stays\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&canonical, fs::Permissions::from_mode(0o640)).unwrap();
    }
    let cwd = Home::new();
    let (code, _, err) = super::home_config_selection_tests::command(crate::Home::Absolute(home.0.clone()), &cwd.0, &["state", "off"]);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(fs::read(&canonical).unwrap(), b"# keep\nstate = false  # recording\nsavings_line = false\n");
    assert_eq!(fs::read(legacy).unwrap(), b"state = true\n# legacy stays\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(canonical).unwrap().permissions().mode() & 0o777, 0o640);
    }
}

#[test]
fn state_switch_refuses_invalid_canonical_instead_of_editing_legacy() {
    let home = Home::new();
    let canonical = home.0.join(".code-chi").join("cctao.toml");
    fs::create_dir_all(canonical.parent().unwrap()).unwrap();
    fs::write(&canonical, b"state = [invalid\n").unwrap();
    let legacy = home.config("state = true\n");
    let cwd = Home::new();
    let (code, _, err) = super::home_config_selection_tests::command(crate::Home::Absolute(home.0.clone()), &cwd.0, &["state", "off"]);
    assert_eq!(code, 2);
    assert!(err.contains(canonical.to_str().unwrap()), "{err}");
    assert_eq!(fs::read(canonical).unwrap(), b"state = [invalid\n");
    assert_eq!(fs::read(legacy).unwrap(), b"state = true\n");
}

#[test]
fn state_switch_keeps_disk_change_when_stdout_fails() {
    let home = Home::new();
    let path = home.config("  state = true   # keep\nsavings_line = false\n");
    let mut out = crate::app::failing_out::FailingOut::after(0);
    let mut err = Vec::new();

    let code = run_state(&StateArgs::Set { on: false }, Some(&home.0), &host::Disk, &mut out, &mut err);

    assert_eq!(code, 2);
    assert_eq!(err, b"cctao: cannot write the report: disk full\n");
    assert_eq!(fs::read(path).unwrap(), b"  state = false   # keep\nsavings_line = false\n");
}

#[cfg(unix)]
macro_rules! run_state_link_cases {
    ($(($name:ident, $input:literal, $code:literal, $after:literal)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let home = Home::new();
            let outside = Home::new();
            let target = outside.0.join("config.toml");
            fs::write(&target, $input).unwrap();
            let path = home.config("");
            fs::remove_file(&path).unwrap();
            std::os::unix::fs::symlink(&target, &path).unwrap();
            let (code, out, err) = set(&home.0, false);
            assert_eq!(code, $code);
            if $code == 0 {
                assert!(out.starts_with("recording off: "), "{out}");
                assert_eq!(err, "");
            } else {
                assert_eq!(out, "");
                assert!(err.contains("is a symbolic link (override: config_through_link)"), "{err}");
                assert!(err.contains(&format!("fix or remove {}", path.display())), "{err}");
            }
            assert_eq!(fs::read_to_string(&target).unwrap(), $after);
            assert!(fs::symlink_metadata(&path).unwrap().file_type().is_symlink());
            assert_eq!(fs::read_link(&path).unwrap(), target);
        }
    )+};
}

#[cfg(unix)]
run_state_link_cases!(
    (run_state_link_without_override, "state = true # kept\nsavings_line = false\n", 2, "state = true # kept\nsavings_line = false\n"),
    (run_state_link_with_override, "state = true # kept\nsavings_line = false\n[refusal_overrides]\nconfig_through_link = true\n", 0, "state = false # kept\nsavings_line = false\n[refusal_overrides]\nconfig_through_link = true\n"),
);

#[cfg(unix)]
#[test]
fn state_switch_names_a_linked_folder_without_writing_through_it() {
    use program_path::joined_parts;

    for linked in [".code-chi"] {
        let home = Home::new();
        let target = Home::new();
        let path = joined_parts(&home.0, linked);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&target.0, &path).unwrap();

        let (code, _, err) = set(&home.0, false);
        assert_eq!(code, 2, "{linked}");
        assert!(err.contains(&format!("fix or remove {}", path.display())), "{linked}: {err}");
        assert!(err.contains("(override: config_through_link)"), "{linked}: {err}");
        assert!(!err.contains(&format!("fix or remove {}", joined_parts(&home.0, ".code-chi/cctao.toml").display())), "{linked}: {err}");
        assert_eq!(fs::read_dir(&target.0).unwrap().count(), 0, "{linked}");
    }
}

#[test]
fn write_through_temp_keeps_destination_and_removes_temp_when_rename_fails() {
    let home = Home::new();
    let dest = home.0.join("destination");
    fs::create_dir(&dest).unwrap();
    fs::write(dest.join("original"), b"original bytes").unwrap();

    assert!(crate::write_through_temp::write_through_temp(&host::Disk, &dest, b"replacement bytes", Some(0o644)).is_err());
    assert!(dest.is_dir());
    assert_eq!(fs::read(dest.join("original")).unwrap(), b"original bytes");
    assert!(fs::read_dir(&home.0).unwrap().all(|entry| !entry.unwrap().file_name().to_string_lossy().ends_with(".installing")));
}

#[test]
fn state_switch_refuses_invalid_toml_without_modifying_it() {
    let home = Home::new();
    let input = b"state = [not toml\n";
    let path = home.config(std::str::from_utf8(input).unwrap());
    let (code, _, err) = set(&home.0, false);
    assert_eq!(code, 2);
    assert!(err.contains(&format!("fix or remove {}", path.display())), "{err}");
    assert_eq!(fs::read(path).unwrap(), input);
}
