// codechi:test rit
//! Bounded state through checks against a test-owned home.

use super::super::run_check_savings_tests::{check, checked, printed_body, run, world};
use super::super::CheckWorld;
use crate::{CheckArgs, StateBound};
use ccvcslib::VcsError;
use report::Oid;
use rules::{Engine, RelPath, RuleFile};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, UNIX_EPOCH};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Home(PathBuf);
impl Home {
    fn new() -> Self {
        loop {
            let path = std::env::temp_dir().join(format!("cctao-state-bound-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("create HOME: {e}"),
            }
        }
    }
    fn state(&self) -> PathBuf { self.0.join(".local/state/cctao") }
}
impl Drop for Home {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

fn three_commits(_: &Path, rev: &str) -> Result<Option<Oid>, VcsError> {
    let hex = match rev { "HEAD" => '1', "HEAD~1" => '2', "HEAD~2" => '3', _ => return Ok(None) };
    Ok(Oid::parse(&hex.to_string().repeat(40)))
}

fn counted_check(home: &Home, folder: &Home, now: u64, bound: StateBound) {
    let home_path = || Some(home.0.clone());
    let read = |_: &Path| Ok(RuleFile::parse("version = 1\n[[rule]]\nid = \"q\"\nengine = \"ruff\"\ncheck = \"F401\"\nfix = \"Remove import.\"\n", &folder.0).unwrap());
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
        checked(vec![run("q", Engine::Ruff, Some(400)).with_files(vec![RelPath::new("a.py")]).with_reads(vec![])])
    };
    let clock = || now;
    let w = CheckWorld { home: &home_path, read: &read, run_rules: &runs, rev_parse: &three_commits, now: &clock, bound, ..world() };
    let (code, out, err) = check(&CheckArgs { json: true, ..CheckArgs::default() }, &w);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(printed_body(&out).1["engine_runs"], 1);
}

#[test]
fn state_bound_rotates_savings_and_replaces_the_older_file() {
    let home = Home::new();
    let folder = Home::new();
    let log = home.state().join("savings.jsonl");
    let older = home.state().join("savings.jsonl.1");
    let bound = StateBound { log_bytes: 1, ..StateBound::DEFAULT };
    let mut previous = String::new();
    for (step, now, contents) in [(1, 1_795_680_000, "first"), (2, 1_795_680_001, "second"), (3, 1_795_680_002, "third")] {
        fs::write(folder.0.join("a.py"), contents).unwrap();
        counted_check(&home, &folder, now, bound);
        let current = fs::read_to_string(&log).unwrap();
        assert_eq!(current.lines().count(), 1, "step {step}");
        if step > 1 {
            assert_eq!(fs::read_to_string(&older).unwrap(), previous, "step {step}");
            assert_ne!(current, previous, "step {step}");
        }
        previous = current;
    }
}

#[cfg(unix)]
#[test]
fn state_bound_refuses_rotation_onto_a_link() {
    use std::os::unix::fs::symlink;
    let home = Home::new();
    let folder = Home::new();
    fs::write(folder.0.join("a.py"), "first").unwrap();
    fs::create_dir_all(home.state()).unwrap();
    let log = home.state().join("savings.jsonl");
    let older = home.state().join("savings.jsonl.1");
    let target = home.0.join("target");
    fs::write(&log, "original log\n").unwrap();
    fs::write(&target, "target contents\n").unwrap();
    symlink(&target, &older).unwrap();
    counted_check(&home, &folder, 1_795_680_000, StateBound { log_bytes: 1, ..StateBound::DEFAULT });
    assert_eq!(fs::read(&log).unwrap(), b"original log\n");
    assert_eq!(fs::read(&target).unwrap(), b"target contents\n");
    assert!(fs::symlink_metadata(older).unwrap().file_type().is_symlink());
}

#[test]
fn state_bound_restarts_an_overfull_session_keys_file() {
    let home = Home::new();
    let fresh = Home::new();
    let folder = Home::new();
    fs::write(folder.0.join("a.py"), "first").unwrap();
    let sessions = home.state().join("sessions");
    fs::create_dir_all(&sessions).unwrap();
    let keys = sessions.join("test-session.keys");
    fs::write(&keys, "not a key\nalso not a key\n").unwrap();
    counted_check(&fresh, &folder, 1_795_680_000, StateBound::DEFAULT);
    counted_check(&home, &folder, 1_795_680_000, StateBound { keys_bytes: 1, ..StateBound::DEFAULT });
    let expected = fs::read(fresh.state().join("sessions/test-session.keys")).unwrap();
    assert_eq!(expected.split(|b| *b == b'\n').filter(|line| !line.is_empty()).count(), 1);
    assert_eq!(fs::read(keys).unwrap(), expected);
}

#[test]
fn state_bound_keeps_idle_keys_when_the_keys_append_is_refused() {
    const NOW: u64 = 2_000_000_000;
    let home = Home::new();
    let folder = Home::new();
    fs::write(folder.0.join("a.py"), "first").unwrap();
    let sessions = home.state().join("sessions");
    fs::create_dir_all(&sessions).unwrap();
    let old = sessions.join("old.keys");
    fs::write(&old, b"old key\n").unwrap();
    fs::File::options().write(true).open(&old).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(NOW - 31 * 86_400)).unwrap();
    let own = sessions.join("test-session.keys");
    fs::create_dir(&own).unwrap();

    counted_check(&home, &folder, NOW, StateBound::DEFAULT);
    assert_eq!(fs::read(&old).unwrap(), b"old key\n");
    assert!(own.is_dir());
}

#[test]
fn state_bound_sweeps_only_other_idle_session_keys() {
    const NOW: u64 = 2_000_000_000;
    let home = Home::new();
    let folder = Home::new();
    fs::write(folder.0.join("a.py"), "first").unwrap();
    let sessions = home.state().join("sessions");
    fs::create_dir_all(&sessions).unwrap();
    for (name, age) in [("old.keys", 31 * 86_400), ("recent.keys", 86_400), ("test-session.keys", 31 * 86_400)] {
        let path = sessions.join(name);
        fs::write(&path, "not a key\n").unwrap();
        fs::File::options().write(true).open(path).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(NOW - age)).unwrap();
    }
    counted_check(&home, &folder, NOW, StateBound::DEFAULT);
    assert!(!sessions.join("old.keys").exists());
    assert_eq!(fs::read(sessions.join("recent.keys")).unwrap(), b"not a key\n");
    let own = fs::read_to_string(sessions.join("test-session.keys")).unwrap();
    assert!(own.starts_with("not a key\n"));
    assert_eq!(own.lines().count(), 2);
}
