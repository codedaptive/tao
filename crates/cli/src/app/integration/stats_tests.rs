// codechi:test zit
use super::home::Home;
use super::run_check_savings_tests::{check, checked, run, world};
use super::super::{check_world::CheckWorld, run_stats::run_stats, stats_world::StatsWorld};
use crate::args::{Since, StatsArgs};
use crate::{CheckArgs, ProcessValues};
use ports_fakes::FakeClock;
use rules::{Engine, RelPath, RuleFile};
use std::fs;
use std::io;
use std::path::Path;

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
    assert_eq!(out, "0 findings (0 errors, 0 warnings; 0 security), 0 silenced, 0 exceptions in force, 0 not available, 0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified, 0 uncertain\nnext: nothing to do\n");
    for (time, checks, saved) in [(1_795_680_000, 1, 949), (1_795_680_000 + 8 * 86_400, 0, 0)] {
        for json in [false, true] {
            let clock = FakeClock::new(time);
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = run_stats(&StatsArgs { since: Since::Days(7), json }, &StatsWorld::real(Some(home.0.clone()), &clock), &mut out, &mut err);
            assert_eq!((code, err.as_slice()), (0, b"".as_slice()), "time={time} json={json}");
            let out = String::from_utf8(out).unwrap();
            if json {
                let value: serde_json::Value = serde_json::from_str(&out).unwrap();
                let repositories = if checks == 1 { serde_json::json!([{ "folder": folder.0.to_str().unwrap(), "checks": 1, "tokens_saved": 949 }]) } else { serde_json::json!([]) };
                assert_eq!(value["repositories"], repositories, "time={time}");
                assert_eq!(value["total"], serde_json::json!({ "checks": checks, "tokens_saved": saved }), "time={time}");
                assert_eq!(value["estimate"], true);
            } else if checks == 1 {
                assert!(out.contains(&format!("{}  1 checks  ≈ 949 tokens saved\n", folder.0.display())), "{out}");
                assert!(out.contains("total  1 checks  ≈ 949 tokens saved\n"), "{out}");
            } else {
                assert_eq!(out, "total  0 checks  ≈ 0 tokens saved\nThese figures are estimates: characters / 4 of the engines' raw output less cctao's answer, an upper bound against reading that output whole.\n");
            }
        }
    }
}

#[test]
fn stats_dispatch_reads_the_passed_home_and_clock() {
    let home = Home::new();
    let folder = Home::new();
    let logs = home.0.join(".local/state/cctao");
    fs::create_dir_all(&logs).unwrap();
    let line = serde_json::json!({"time":"2026-11-26T08:00:00Z", "folder":folder.0.to_str().unwrap(), "output_tokens":47, "baseline_tokens":1000});
    fs::write(logs.join("savings.jsonl"), format!("{line}\n")).unwrap();
    for passed_home in [Some(home.0.clone()), None] {
        let clock = FakeClock::new(1_795_680_000);
        let process = ProcessValues { home: passed_home.clone().map_or(crate::Home::Unset, crate::Home::Absolute), vars: engines::EnvVars::default(), exe: Err(io::Error::other("no exe")), interactive: false, clock: &clock };
        let args = vec!["stats".to_string(), "--json".to_string()];
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = crate::run(&args, &folder.0, process, &mut out, &mut err);
        assert_eq!((code, err.as_slice()), (0, b"".as_slice()), "home={passed_home:?}");
        if passed_home.is_none() {
            assert_eq!(String::from_utf8(out).unwrap(), "{\"since\":\"2026-11-19T08:00:00Z\",\"repositories\":[],\"total\":{\"checks\":0,\"tokens_saved\":0},\"estimate\":true,\"method\":\"These figures are estimates: characters / 4 of the engines' raw output less cctao's answer, an upper bound against reading that output whole.\"}\n");
        } else {
            let value: serde_json::Value = serde_json::from_slice(&out).unwrap();
            assert_eq!(value["since"], "2026-11-19T08:00:00Z");
            assert_eq!(value["repositories"], serde_json::json!([{"folder":folder.0.to_str().unwrap(), "checks":1, "tokens_saved":953}]));
            assert_eq!(value["total"], serde_json::json!({"checks":1, "tokens_saved":953}));
        }
    }
}
