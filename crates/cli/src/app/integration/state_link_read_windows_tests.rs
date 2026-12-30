// codechi:test zit

use super::home::Home;
use super::home_config_selection_tests::command;
use super::run_check_savings_tests::{check, checked, printed_body, run, world};
use crate::app::CheckWorld;
use crate::CheckArgs;
use ports::RepoError;
use report::Oid;
use rules::{Engine, RelPath, RuleFile};
use std::cell::Cell;
use std::fs;
use std::os::windows::fs::symlink_file;
use std::path::Path;

const RULE: &str = "version = 1\n[[rule]]\nid = \"q\"\nengine = \"ruff\"\ncheck = \"F401\"\nfix = \"Remove import.\"\n";
const OFF: &[u8] = b"state = false\n";
const ON: &[u8] = b"state = true\n";

fn three_commits(_: &Path, rev: &str) -> Result<Option<Oid>, RepoError> {
    let hex = match rev { "HEAD" => '1', "HEAD~1" => '2', "HEAD~2" => '3', _ => return Ok(None) };
    Ok(Oid::parse(&hex.to_string().repeat(40)))
}

fn linked_read(canonical_selected: bool) {
    let home = Home::new();
    let repo = Home::new();
    let outside = Home::new();
    let canonical_dir = home.0.join(".code-chi");
    let canonical = canonical_dir.join("cctao.toml");
    let legacy = home.0.join(".config").join("cctao").join("config.toml");
    let selected = if canonical_selected { &canonical } else { &legacy };
    let target = outside.0.join("settings.toml");
    fs::write(&target, OFF).unwrap();
    fs::create_dir_all(selected.parent().unwrap()).unwrap();
    if canonical_selected {
        fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        fs::write(&legacy, ON).unwrap();
    }
    symlink_file(&target, selected).unwrap_or_else(|error| {
        panic!("creating a Windows file symlink requires Developer Mode or administrator privileges: {error}")
    });
    fs::write(repo.0.join("a.py"), b"import os\n").unwrap();
    assert_eq!(engines::HOME_VAR, "USERPROFILE");
    let vars = crate::env_vars_of([(engines::HOME_VAR.into(), home.0.as_os_str().to_owned())]);
    let process_home = crate::home_from(vars.get(engines::HOME_VAR).map(Into::into));
    assert_eq!(process_home, crate::Home::Absolute(home.0.clone()));
    let home_path = || match &process_home {
        crate::Home::Absolute(path) => Some(path.clone()),
        _ => None,
    };
    let read = |_: &Path| Ok(RuleFile::parse(RULE, &repo.0).unwrap());
    let calls = Cell::new(0);
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
        calls.set(calls.get() + 1);
        checked(vec![run("q", Engine::Ruff, Some(400))
            .with_files(vec![RelPath::new("a.py")]).with_reads(vec![])])
    };
    let w = CheckWorld {
        home: &home_path, toplevel: &|_| Ok(repo.0.clone()), read: &read,
        run_rules: &runs, rev_parse: &three_commits, now: &|| 1_795_680_000,
        ..world()
    };
    let unchanged = || {
        assert!(fs::symlink_metadata(selected).unwrap().file_type().is_symlink());
        assert_eq!(fs::read_link(selected).unwrap(), target);
        assert_eq!(fs::read(&target).unwrap(), OFF);
        assert_eq!(fs::read(selected).unwrap(), OFF);
        assert!(!home.0.join(".local").join("state").join("cctao").exists());
        if canonical_selected {
            assert!(fs::symlink_metadata(&legacy).unwrap().file_type().is_file());
            assert_eq!(fs::read(&legacy).unwrap(), ON);
        } else {
            assert!(!canonical.exists());
            assert!(!canonical_dir.exists());
        }
    };
    let (code, out, err) = check(&CheckArgs { json: true, ..CheckArgs::default() }, &w);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(calls.get(), 1);
    let (_, saved) = printed_body(&out);
    assert_eq!(saved["engine_runs"], 0);
    assert_eq!(saved["counted"][0]["chars"], 0);
    unchanged();

    let (code, out, err) = command(process_home.clone(), &repo.0, &["state", "--json"]);
    assert_eq!((code, err.as_str()), (0, ""));
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(value["recording"], false);
    assert_eq!(value["config"]["path"], selected.to_str().unwrap());
    unchanged();
}

#[test]
fn linked_canonical_off_wins_over_regular_legacy_on() {
    linked_read(true);
}

#[test]
fn linked_legacy_off_is_selected_when_canonical_is_absent() {
    linked_read(false);
}
