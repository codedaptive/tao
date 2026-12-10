//! A check recorded under a test-owned HOME is visible to stats.

use super::super::run_check_savings_tests::{check, checked, run, world};
use super::super::{check_world::CheckWorld, run_stats::run_stats, stats_world::StatsWorld};
use crate::args::{Since, StatsArgs};
use crate::CheckArgs;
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
            let path = std::env::temp_dir().join(format!("cctao-stats-home-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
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

#[test]
fn check_without_line_is_counted_by_stats() {
    let home = Home::new();
    let folder = Home::new();
    let home_path = || Some(home.0.clone());
    let now = || 1_795_680_000;
    let read = |_: &Path| Ok(RuleFile::parse("version = 1\n[[rule]]\nid = \"q\"\nengine = \"ruff\"\ncheck = \"F401\"\nfix = \"Remove import.\"\n", &folder.0).unwrap());
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, Some(4000))]);
    let w = CheckWorld { home: &home_path, now: &now, env: &|_| None, read: &read, run_rules: &runs, rev_parse: &|_, _| Ok(None), ..world() };
    let (code, out, err) = check(&CheckArgs::default(), &w);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(out, "0 findings (0 error, 0 warning; 0 security), 0 silenced, 0 exceptions in force, 0 not available, 0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified\nnext: nothing to do\n");
    // 4,000 raw characters = 1,000 tokens; the 187-character body rounds to 47, leaving 953.
    for json in [false, true] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run_stats(&StatsArgs { since: Since::Days(7), json }, &StatsWorld { home: &home_path, now: &now, ..StatsWorld::real() }, &mut out, &mut err);
        assert_eq!((code, err.as_slice()), (0, b"".as_slice()), "json={json}");
        let out = String::from_utf8(out).unwrap();
        if json {
            let value: serde_json::Value = serde_json::from_str(&out).unwrap();
            assert_eq!(value["repositories"], serde_json::json!([{ "folder": folder.0.to_str().unwrap(), "checks": 1, "tokens_saved": 953 }]));
            assert_eq!(value["total"], serde_json::json!({ "checks": 1, "tokens_saved": 953 }));
            assert_eq!(value["estimate"], true);
        } else {
            assert!(out.contains(&format!("{}  1 checks  ≈ 953 tokens saved\n", folder.0.display())), "{out}");
            assert!(out.contains("total  1 checks  ≈ 953 tokens saved\n"), "{out}");
        }
    }
}
