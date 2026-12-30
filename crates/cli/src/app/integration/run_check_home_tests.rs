// codechi:test zit

use super::home::Home;
use super::run_check_savings_tests::{assert_clean_body, check, checked, output_tokens, printed_body, run, world};
use super::super::CheckWorld;
use crate::app::rule_file_on_disk::rule_file_on_disk;
use crate::CheckArgs;
use ports::RepoError;
use report::Oid;
use rules::{Engine, Kind, RelPath, RuleFile};
use std::fs;
use std::path::{Path, PathBuf};

const ONCE_RULE: &str = "version = 1\n[[rule]]\nid = \"q\"\nengine = \"ruff\"\ncheck = \"F401\"\nfix = \"Remove import.\"\n";

fn config(home: &Home, text: &str) {
    let dir = home.0.join(".config/cctao");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("config.toml"), text).unwrap();
}

fn log(home: &Home) -> PathBuf { home.0.join(".local/state/cctao/savings.jsonl") }

#[test]
fn failed_report_appends_neither_savings_nor_telemetry() {
    for json in [false, true] {
        let home = Home::new();
        let folder = Home::new();
        fs::write(folder.0.join("a.py"), "first").unwrap();
        let home_path = || Some(home.0.clone());
        let session = |name: &str| (name == "CCTAO_SESSION").then(|| "s1".to_string());
        let read = |_: &Path| Ok(RuleFile::parse(ONCE_RULE, &folder.0).unwrap());
        let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
            checked(vec![run("q", Engine::Ruff, Some(400)).with_files(vec![RelPath::new("a.py")]).with_reads(vec![])])
        };
        let w = CheckWorld { home: &home_path, env: &session, read: &read, run_rules: &runs, rev_parse: &three_commits, ..world() };
        let mut out = super::super::failing_out::FailingOut::after(5);
        let mut err = Vec::new();
        let code = crate::app::run_check(&CheckArgs { json, ..CheckArgs::default() }, Path::new("/repo"), &w, &mut out, &mut err);
        assert_eq!(code, 2, "json={json}");
        assert_eq!(err, b"cctao: cannot write the report: disk full\n", "json={json}");
        assert_eq!(out.written.len(), 5, "json={json}");
        assert!(!log(&home).exists(), "json={json}");
        assert!(!home.0.join(".local/state/cctao/sessions/s1.keys").exists(), "json={json}");
        assert!(!home.0.join(".local/state/cctao/telemetry").exists(), "json={json}");
    }
}

#[test]
fn session_keys_count_each_readable_run_once() {
    for (name, session, listed, file_exists, blocked, expected, store_lines) in [
        ("unset", None, true, true, false, 1, 0),
        ("empty", Some(""), true, true, false, 1, 0),
        ("slash", Some("a/b"), true, true, false, 1, 0),
        ("dots", Some(".."), true, true, false, 1, 0),
        ("backslash", Some("a\\b"), true, true, false, 1, 0),
        ("colon", Some("a:b"), true, true, false, 1, 0),
        ("unknown files", Some("s1"), false, true, false, 1, 0),
        ("missing file", Some("s1"), true, false, false, 1, 0),
        ("blocked store", Some("s1"), true, true, true, 1, 0),
    ] {
        let home = Home::new();
        let folder = Home::new();
        if file_exists { fs::write(folder.0.join("a.py"), "first").unwrap(); }
        let sessions = home.0.join(".local/state/cctao/sessions");
        if blocked {
            fs::create_dir_all(sessions.parent().unwrap()).unwrap();
            fs::write(&sessions, "occupied").unwrap();
        }
        let home_path = || Some(home.0.clone());
        let session_value = |name: &str| (name == "CCTAO_SESSION").then(|| session.map(str::to_string)).flatten();
        let read = |_: &Path| Ok(RuleFile::parse(ONCE_RULE, &folder.0).unwrap());
        let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
            let r = run("q", Engine::Ruff, Some(400));
            checked(vec![if listed { r.with_files(vec![RelPath::new("a.py")]).with_reads(vec![]) } else { r }])
        };
        let w = CheckWorld { home: &home_path, env: &session_value, read: &read, run_rules: &runs, rev_parse: &three_commits, ..world() };
        for _ in 0..2 {
            let (code, out, err) = check(&CheckArgs { json: true, ..CheckArgs::default() }, &w);
            assert_eq!((code, err.as_str()), (0, ""), "{name}");
            let (_, saved) = printed_body(&out);
            assert_eq!(saved["engine_runs"], expected, "{name}");
            assert_eq!(saved["counted"][0]["chars"], expected * 400, "{name}");
        }
        let store = sessions.join("s1.keys");
        assert_eq!(fs::read_to_string(&store).map(|s| s.lines().count()).unwrap_or(0), store_lines, "{name}");
        if !matches!(session, Some("s1")) {
            assert!(!sessions.exists(), "{name}");
            let log = fs::read_to_string(log(&home)).unwrap();
            assert_eq!(log.lines().count(), 2, "{name}");
            for line in log.lines() {
                let record: serde_json::Value = serde_json::from_str(line).unwrap();
                assert!(record["session"].is_null(), "{name}: {line}");
                assert_eq!(record["baseline_tokens"], 100, "{name}");
            }
        }
    }
}

#[test]
fn session_store_tracks_first_repeat_and_changed_file() {
    let home = Home::new();
    let folder = Home::new();
    fs::write(folder.0.join("a.py"), "first").unwrap();
    fs::write(folder.0.join("ruff.toml"), "first").unwrap();
    let home_path = || Some(home.0.clone());
    let session = |name: &str| match name {
        "CCTAO_SESSION" => Some("s1".to_string()),
        "CCTAO_TOKENS_SAVED" => Some("1".to_string()),
        _ => None,
    };
    let read = |_: &Path| Ok(RuleFile::parse(ONCE_RULE, &folder.0).unwrap());
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
        checked(vec![run("q", Engine::Ruff, Some(400)).with_files(vec![RelPath::new("a.py")]).with_reads(vec![RelPath::new("ruff.toml")])])
    };
    let w = CheckWorld { home: &home_path, env: &session, read: &read, run_rules: &runs, rev_parse: &three_commits, ..world() };
    let store = home.0.join(".local/state/cctao/sessions/s1.keys");
    for (step, json, expected, lines) in [("first", false, 1, 1), ("repeat", true, 0, 1), ("changed", true, 1, 2), ("config", true, 1, 3)] {
        if step == "changed" { fs::write(folder.0.join("a.py"), "second").unwrap(); }
        if step == "config" { fs::write(folder.0.join("ruff.toml"), "second").unwrap(); }
        let (code, out, err) = check(&CheckArgs { json, ..CheckArgs::default() }, &w);
        assert_eq!((code, err.as_str()), (0, ""), "{step}");
        if json {
            let (_, saved) = printed_body(&out);
            assert_eq!(saved["engine_runs"], expected, "{step}");
            assert_eq!(saved["counted"][0]["chars"], expected * 400, "{step}");
        } else {
            assert!(out.starts_with("[cctao] tokens saved"), "{step}: {out}");
        }
        let keys = fs::read_to_string(&store).unwrap();
        assert_eq!(keys.lines().count(), lines, "{step}");
        assert!(keys.lines().all(|k| k.len() == 16 && k.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))));
        assert_eq!(fs::read_to_string(log(&home)).unwrap().lines().count(), lines, "{step}");
        if step == "repeat" {
            let (code, text, err) = check(&CheckArgs::default(), &w);
            assert_eq!((code, err.as_str()), (0, ""));
            assert!(!text.contains("tokens saved"));
            assert_eq!(fs::read_to_string(log(&home)).unwrap().lines().count(), 1);
        }
    }
}

#[test]
fn cctao_session_alone_names_the_logged_session() {
    let home = Home::new();
    let home_path = || Some(home.0.clone());
    let env = |name: &str| (name == "CCTAO_SESSION").then(|| "chosen".to_string());
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, Some(400))]);
    let w = CheckWorld { home: &home_path, env: &env, run_rules: &runs, rev_parse: &three_commits, ..world() };
    let (code, _, err) = check(&CheckArgs::default(), &w);
    assert_eq!((code, err.as_str()), (0, ""));
    let record: serde_json::Value = serde_json::from_str(&fs::read_to_string(log(&home)).unwrap()).unwrap();
    assert_eq!(record["session"], "chosen");
    assert_eq!(record["baseline_tokens"], 100);
}

#[test]
fn cctao_session_wins_for_keys_and_log() {
    let home = Home::new();
    let folder = Home::new();
    fs::write(folder.0.join("a.py"), "first").unwrap();
    let home_path = || Some(home.0.clone());
    let env = |name: &str| match name {
        "CCTAO_SESSION" => Some("chosen".to_string()),
        "CODETEAM_SESSION" => Some("other".to_string()),
        _ => None,
    };
    let read = |_: &Path| Ok(RuleFile::parse(ONCE_RULE, &folder.0).unwrap());
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
        checked(vec![run("q", Engine::Ruff, Some(400)).with_files(vec![RelPath::new("a.py")]).with_reads(vec![])])
    };
    let w = CheckWorld { home: &home_path, env: &env, read: &read, run_rules: &runs, rev_parse: &three_commits, ..world() };
    let (code, out, err) = check(&CheckArgs { json: true, ..CheckArgs::default() }, &w);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(printed_body(&out).1["engine_runs"], 1);
    let sessions = home.0.join(".local/state/cctao/sessions");
    assert!(sessions.join("chosen.keys").is_file());
    assert!(!sessions.join("other.keys").exists());
    let record: serde_json::Value = serde_json::from_str(&fs::read_to_string(log(&home)).unwrap()).unwrap();
    assert_eq!(record["session"], "chosen");
}

// A file symlink on Windows needs admin rights or developer mode, and a junction links folders only.
#[cfg(unix)]
#[test]
fn session_store_link_is_never_followed() {
    use std::os::unix::fs::symlink;
    let home = Home::new();
    let folder = Home::new();
    fs::write(folder.0.join("a.py"), "first").unwrap();
    let sessions = home.0.join(".local/state/cctao/sessions");
    fs::create_dir_all(&sessions).unwrap();
    let target = home.0.join("outside");
    fs::write(&target, "unchanged\n").unwrap();
    symlink(&target, sessions.join("s1.keys")).unwrap();
    let home_path = || Some(home.0.clone());
    let session = |name: &str| (name == "CCTAO_SESSION").then(|| "s1".to_string());
    let read = |_: &Path| Ok(RuleFile::parse(ONCE_RULE, &folder.0).unwrap());
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, Some(400)).with_files(vec![RelPath::new("a.py")]).with_reads(vec![])]);
    let w = CheckWorld { home: &home_path, env: &session, read: &read, run_rules: &runs, rev_parse: &three_commits, ..world() };
    for _ in 0..2 {
        let (code, out, err) = check(&CheckArgs { json: true, ..CheckArgs::default() }, &w);
        assert_eq!((code, err.as_str()), (0, ""));
        let (_, saved) = printed_body(&out);
        assert_eq!(saved["engine_runs"], 1);
        assert_eq!(saved["counted"][0]["chars"], 400);
        assert_eq!(fs::read_to_string(&target).unwrap(), "unchanged\n");
    }
}

fn three_commits(_: &Path, rev: &str) -> Result<Option<Oid>, RepoError> {
    let hex = match rev {
        "HEAD" => '1',
        "HEAD~1" => '2',
        "HEAD~2" => '3',
        _ => return Ok(None),
    };
    Ok(Oid::parse(&hex.to_string().repeat(40)))
}

#[test]
fn disabled_line_leaves_text_json_and_logging_available() {
    let home = Home::new();
    config(&home, "savings_line = false\n");
    let home_path = || Some(home.0.clone());
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, Some(400))]);
    let w = CheckWorld { home: &home_path, now: &|| 1795680000, rev_parse: &three_commits, run_rules: &runs, ..world() };
    let (code, text, err) = check(&CheckArgs::default(), &w);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_clean_body(&text);
    let (code, out, err) = check(&CheckArgs { json: true, ..CheckArgs::default() }, &w);
    assert_eq!((code, err.as_str()), (0, ""));
    let (body, saved) = printed_body(&out);
    assert_eq!(saved["engine_runs"], 1);
    assert_eq!(saved["baseline_tokens"], 100);
    let chars = body.chars().count();
    assert_eq!(saved["output_chars"], chars);
    let tokens = output_tokens(chars);
    let tokens_saved = 100usize.saturating_sub(tokens);
    assert_eq!(output_tokens(231), 58);
    assert_eq!(saved["output_tokens"], tokens);
    assert_eq!(saved["tokens_saved"], tokens_saved);
    assert_eq!(saved["percent"], tokens_saved);
    assert_eq!(fs::read_to_string(log(&home)).unwrap(), format!(concat!(
        "{{\"time\":\"2026-11-26T08:00:00Z\",\"folder\":\"/repo\",\"verb\":\"check\",\"output_tokens\":{},\"baseline_tokens\":100,\"session\":\"test-session\"}}\n",
        "{{\"time\":\"2026-11-26T08:00:00Z\",\"folder\":\"/repo\",\"verb\":\"check\",\"output_tokens\":{},\"baseline_tokens\":100,\"session\":\"test-session\"}}\n"
    ), output_tokens(text.chars().count()), tokens));
}

#[test]
fn disabled_switch_leaves_the_entire_saved_object_unchanged() {
    let home = Home::new();
    config(&home, "savings_line = true\n");
    let home_path = || Some(home.0.clone());
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, Some(400))]);
    let w = CheckWorld { home: &home_path, now: &|| 1795680000, rev_parse: &three_commits, run_rules: &runs, ..world() };
    let args = CheckArgs { json: true, ..CheckArgs::default() };
    let (on_code, on_out, on_err) = check(&args, &w);
    config(&home, "savings_line = false\n");
    let (off_code, off_out, off_err) = check(&args, &w);
    assert_eq!((on_code, on_err.as_str(), off_code, off_err.as_str()), (0, "", 0, ""));
    let on: serde_json::Value = serde_json::from_str(&on_out).unwrap();
    let off: serde_json::Value = serde_json::from_str(&off_out).unwrap();
    assert!(on["saved"].is_object());
    assert_eq!(off["saved"], on["saved"]);
}

#[test]
fn unknown_config_key_warns_once_and_keeps_the_default_line_off() {
    let home = Home::new();
    config(&home, "extra = true\n");
    let home_path = || Some(home.0.clone());
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, Some(400))]);
    let (code, out, err) = check(&CheckArgs::default(), &CheckWorld { home: &home_path, env: &|_| None, now: &|| 1795680000, rev_parse: &three_commits, run_rules: &runs, ..world() });
    assert_eq!(code, 0);
    assert_eq!(err, format!("cctao: ignoring {}: unknown key `extra`\n", home.0.join(".config/cctao/config.toml").display()));
    assert_clean_body(&out);
}

#[test]
fn json_unknown_config_key_warns_once_without_changing_the_report_or_exit() {
    let home = Home::new();
    let home_path = || Some(home.0.clone());
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, Some(400))]);
    let w = CheckWorld { home: &home_path, now: &|| 1795680000, rev_parse: &three_commits, run_rules: &runs, ..world() };
    let args = CheckArgs { json: true, ..CheckArgs::default() };
    let (baseline_code, baseline_out, baseline_err) = check(&args, &w);
    assert_eq!(baseline_err, "");
    config(&home, "colour = true\n");
    let (code, out, err) = check(&args, &w);
    assert_eq!(code, baseline_code);
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(value.is_object());
    assert!(value["saved"].is_object());
    assert_eq!(value, serde_json::from_str::<serde_json::Value>(&baseline_out).unwrap());
    assert_eq!(err, format!("cctao: ignoring {}: unknown key `colour`\n", home.0.join(".config/cctao/config.toml").display()));
}

#[test]
fn json_invalid_toml_warns_once_when_an_engine_ran() {
    let home = Home::new();
    config(&home, "not = [toml\n");
    let home_path = || Some(home.0.clone());
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, Some(400))]);
    let w = CheckWorld { home: &home_path, now: &|| 1795680000, rev_parse: &three_commits, run_rules: &runs, ..world() };
    let (code, out, err) = check(&CheckArgs { json: true, ..CheckArgs::default() }, &w);
    assert_eq!(code, 0);
    assert!(serde_json::from_str::<serde_json::Value>(&out).unwrap()["saved"].is_object());
    let prefix = format!("cctao: ignoring {}: ", home.0.join(".config/cctao/config.toml").display());
    let reason = err.strip_prefix(&prefix).unwrap();
    assert!(!reason.trim().is_empty(), "{err:?}");
    assert_eq!(err.lines().count(), 1, "{err:?}");
    assert!(err.ends_with('\n'));
}

#[test]
fn json_bad_config_warns_when_no_engine_ran() {
    let home = Home::new();
    config(&home, "colour = true\n");
    let home_path = || Some(home.0.clone());
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, None)]);
    let w = CheckWorld { home: &home_path, now: &|| 1795680000, rev_parse: &three_commits, run_rules: &runs, ..world() };
    let (code, out, err) = check(&CheckArgs { json: true, ..CheckArgs::default() }, &w);
    assert_eq!(code, 0);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&out).unwrap()["saved"]["engine_runs"], 0);
    assert_eq!(err, format!("cctao: ignoring {}: unknown key `colour`\n", home.0.join(".config/cctao/config.toml").display()));
}

#[test]
fn check_reports_invalid_canonical_once_without_falling_back() {
    let home = Home::new();
    let repo = Home::new();
    let canonical = home.0.join(".code-chi/cctao.toml");
    fs::create_dir_all(canonical.parent().unwrap()).unwrap();
    fs::write(&canonical, b"state = [invalid\n").unwrap();
    config(&home, "state = false\n");
    let legacy = home.0.join(".config/cctao/config.toml");
    let rules = repo.0.join("tao.toml");
    fs::write(&rules, "version = 1\n").unwrap();
    let (code, out, err) = super::home_config_selection_tests::command(
        crate::Home::Absolute(home.0.clone()), &repo.0,
        &["check", "--rules", rules.to_str().unwrap(), "--json"],
    );
    assert_eq!(code, 0);
    assert!(serde_json::from_str::<serde_json::Value>(&out).unwrap().is_object());
    assert!(err.starts_with(&format!("cctao: ignoring {}: ", canonical.display())), "{err}");
    assert_eq!(err.matches(canonical.to_str().unwrap()).count(), 1, "{err}");
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(!err.contains(legacy.to_str().unwrap()), "{err}");
    assert_eq!(fs::read(canonical).unwrap(), b"state = [invalid\n");
    assert_eq!(fs::read(legacy).unwrap(), b"state = false\n");
}

#[test]
fn check_ignores_untrusted_canonical_without_falling_back_to_legacy() {
    let home = Home::new();
    let canonical = home.0.join(".code-chi/cctao.toml");
    fs::create_dir_all(canonical.parent().unwrap()).unwrap();
    let bytes = b"state = false\nsavings_line = true\n[refusal_overrides]\nrecords_through_links = true\n";
    fs::write(&canonical, bytes).unwrap();
    config(&home, "state = false\nsavings_line = true\n[refusal_overrides]\nconfig_through_link = true\n");
    let legacy = home.0.join(".config/cctao/config.toml");
    let rules = home.0.join("tao.toml");
    fs::write(&rules, "version = 1\n").unwrap();
    let (code, out, err) = super::home_config_selection_tests::command(
        crate::Home::Absolute(home.0.clone()), &home.0,
        &["check", "--rules", rules.to_str().unwrap(), "--json"],
    );
    assert_eq!(code, 0);
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(value["overrides_in_force"], serde_json::json!([]));
    assert!(err.contains(canonical.to_str().unwrap()), "{err}");
    assert!(err.contains("not applied"), "{err}");
    assert!(!err.contains(legacy.to_str().unwrap()), "{err}");
    assert_eq!(err.lines().count(), 1, "{err}");

    let home_path = || Some(home.0.clone());
    let top = |_: &Path| Ok(home.0.clone());
    let read = |_: &Path| Ok(RuleFile::parse(ONCE_RULE, &home.0).unwrap());
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, Some(400))]);
    let w = CheckWorld { home: &home_path, toplevel: &top, env: &|_| None, read: &read, run_rules: &runs, rev_parse: &three_commits, ..world() };
    let (code, out, err) = check(&CheckArgs::default(), &w);
    assert_eq!(code, 0);
    assert_clean_body(&out);
    assert!(!out.contains("tokens saved"), "{out}");
    assert!(err.contains(canonical.to_str().unwrap()), "{err}");
    assert!(err.contains("not applied"), "{err}");
    assert!(!err.contains(legacy.to_str().unwrap()), "{err}");
    assert_eq!(err.lines().count(), 1, "{err}");
    let record: serde_json::Value = serde_json::from_str(&fs::read_to_string(log(&home)).unwrap()).unwrap();
    assert_eq!(record["baseline_tokens"], 100);
    assert!(home.0.join(".local/state/cctao/telemetry").is_dir());
    assert_eq!(fs::read(canonical).unwrap(), bytes);
    assert_eq!(fs::read(legacy).unwrap(), b"state = false\nsavings_line = true\n[refusal_overrides]\nconfig_through_link = true\n");
}

#[test]
fn failed_report_after_counted_runs_has_no_savings_in_either_format() {
    let home = Home::new();
    let cwd = Home::new();
    let home_path = || Some(home.0.clone());
    fs::write(cwd.0.join("a.py"), "first").unwrap();
    let read = |_: &Path| Ok(RuleFile::parse(ONCE_RULE, &cwd.0).unwrap());
    let session = |name: &str| (name == "CCTAO_SESSION").then(|| "s1".to_string());
    let calls = std::cell::Cell::new(0);
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
        calls.set(calls.get() + 1);
        checked(vec![run("q", Engine::Ruff, Some(400)).with_files(vec![RelPath::new("a.py")]).with_reads(vec![])])
    };
    let fail = |_: &RuleFile, _: Vec<(String, rules::RuleOutcome)>, _: Option<(&Path, &report::Oid)>, _: Vec<(String, String)>, _: &report::ApprovalCheck| {
        Err(report::ReportError::Vcs(ports::RepoError::NotAWorkingCopy))
    };
    let w = CheckWorld { home: &home_path, env: &session, read: &read, now: &|| 1795680000, run_rules: &runs, build_report: &fail, ..world() };
    for json in [false, true] {
        let mut args = CheckArgs::default();
        args.json = json;
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = super::super::run_check(&args, &cwd.0, &w, &mut out, &mut err);
        let out = String::from_utf8(out).unwrap();
        assert_eq!(code, 2);
        assert!(!out.contains("tokens saved"), "{out}");
        if json {
            let value: serde_json::Value = serde_json::from_str(&out).unwrap();
            assert!(value.get("saved").is_none(), "{out}");
        }
        assert!(!log(&home).exists());
        assert!(!home.0.join(".local/state/cctao/sessions/s1.keys").exists());
    }
    assert_eq!(calls.get(), 2);
}

#[test]
fn savings_log_names_rule_file_folder_not_cwd() {
    let home = Home::new();
    let cwd = Home::new();
    let rules_dir = Home::new();
    let rules_path = rules_dir.0.join("tao.toml");
    fs::write(&rules_path, "version = 1\n[[rule]]\nid = \"q\"\nengine = \"ruff\"\ncheck = \"F401\"\nfix = \"Remove import.\"\n").unwrap();
    let home_path = || Some(home.0.clone());
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, Some(400))]);
    let w = CheckWorld { home: &home_path, now: &|| 1795680000, rev_parse: &three_commits, read: &rule_file_on_disk, run_rules: &runs, ..world() };
    let mut args = CheckArgs::default();
    args.rules = Some(rules_path);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(super::super::run_check(&args, &cwd.0, &w, &mut out, &mut err), 0);
    let log = fs::read_to_string(log(&home)).unwrap();
    let value: serde_json::Value = serde_json::from_str(&log).unwrap();
    assert!(rules_dir.0.is_absolute());
    assert_ne!(rules_dir.0, cwd.0);
    assert_eq!(value["folder"].as_str().unwrap(), rules_dir.0.to_str().unwrap());
    assert_eq!(log.lines().count(), 1);
}

#[test]
fn no_session_counts_every_run_and_logs_null() {
    for (name, session) in [("unset", None), ("empty", Some("")), ("non-plain", Some("a/b"))] {
        let home = Home::new();
        let home_path = || Some(home.0.clone());
        let env = |key: &str| if key == "CCTAO_SESSION" { session.map(str::to_string) } else { None };
        let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, Some(400))]);
        let w = CheckWorld { home: &home_path, now: &|| 1795680000, env: &env, rev_parse: &three_commits, run_rules: &runs, ..world() };
        for json in [false, true] {
            let (code, _, err) = check(&CheckArgs { json, ..CheckArgs::default() }, &w);
            assert_eq!((code, err.as_str()), (0, ""), "{name}, json={json}");
        }
        let log = fs::read_to_string(log(&home)).unwrap();
        assert_eq!(log.lines().count(), 2, "{name}");
        for line in log.lines() {
            let record: serde_json::Value = serde_json::from_str(line).unwrap();
            assert!(record["session"].is_null(), "{name}");
            assert_eq!(record["baseline_tokens"], 100, "{name}");
        }
        assert!(!home.0.join(".local/state/cctao/sessions").exists(), "{name}");
    }
}

#[test]
fn no_log_is_created_when_no_engine_ran() {
    let home = Home::new();
    let home_path = || Some(home.0.clone());
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, None)]);
    let (code, out, _) = check(&CheckArgs::default(), &CheckWorld { home: &home_path, now: &|| 1795680000, rev_parse: &three_commits, run_rules: &runs, ..world() });
    assert_eq!(code, 0);
    assert_clean_body(&out);
    assert!(!log(&home).exists());
}

#[test]
fn usage_error_creates_no_log() {
    let home = Home::new();
    let home_path = || Some(home.0.clone());
    let w = CheckWorld { home: &home_path, now: &|| 1795680000, toplevel: &|_| Err(RepoError::NotAWorkingCopy), ..world() };
    let (code, out, _) = check(&CheckArgs::default(), &w);
    assert_eq!((code, out.as_str()), (2, ""));
    assert!(!log(&home).exists());
}

#[test]
fn watch_finding_reaches_telemetry_but_not_output_or_savings() {
    const TEXT: &str = "version = 1\n[[rule]]\nid = \"w\"\nengine = \"ruff\"\ncheck = \"F401\"\nseverity = \"watch\"\nfix = \"Remove import.\"\n";
    let read = |_: &Path| Ok(RuleFile::parse(TEXT, Path::new("/repo")).unwrap());
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
        checked(vec![engines::RuleRun::new(
            "w".into(), Engine::Ruff,
            rules::RuleOutcome::Findings(vec![rules::Finding::new(
                "w", (Engine::Ruff, Kind::Quality, rules::Severity::Watch),
                RelPath::new("src/watch.py"), Some(7), None,
                "Unused watch import", "Remove import.",
            )]),
            Some(400),
        )])
    };
    let repo = ports_fakes::FakeRepo::new();
    let files = ports_fakes::FakeFiles::new();
    let clock = ports_fakes::FakeClock::new(1_795_680_000);
    let w = CheckWorld {
        read: &read, run_rules: &runs,
        build_report: &|r, o, b, n, c| report::build_report_with_no_files_checked(
            r, o, b, n, c, &report::ReportPorts { repo: &repo, files: &files, clock: &clock },
        ),
        ..world()
    };
    let (code, text, err) = check(&CheckArgs::default(), &w);
    assert_eq!((code, err.as_str()), (0, ""));
    let (code, out, err) = check(&CheckArgs { json: true, ..CheckArgs::default() }, &w);
    assert_eq!((code, err.as_str()), (0, ""));
    let (body, saved) = printed_body(&out);
    let json: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(json["findings"], serde_json::json!([]));
    assert!(!out.contains("Unused watch import"));
    assert!(!out.contains("src/watch.py"));

    let home = Home::new();
    let home_path = || Some(home.0.clone());
    let (code, home_text, err) = check(&CheckArgs::default(), &CheckWorld {
        home: &home_path, now: &|| 1795680000, rev_parse: &three_commits, ..w
    });
    assert_eq!((code, err.as_str()), (0, ""));
    let telemetry = fs::read_to_string(home.0.join(
        ".local/state/cctao/telemetry/3333333333333333333333333333333333333333.jsonl"
    )).unwrap();
    assert_eq!(telemetry.lines().count(), 1);
    let record: serde_json::Value = serde_json::from_str(&telemetry).unwrap();
    let rules = record["rules"].as_array().unwrap();
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0]["rule"], "w");
    assert_eq!(rules[0]["findings"].as_array().unwrap().len(), 1);
    assert_eq!(rules[0]["findings"][0]["what"], "Unused watch import");
    assert_eq!(rules[0]["findings"][0]["path"], "src/watch.py");

    assert_eq!(saved["engine_runs"], 0);
    assert_eq!(saved["baseline_tokens"], 0);
    assert_clean_body(&text);
    assert_clean_body(&home_text);
    assert!(!log(&home).exists());
}

#[test]
fn shared_watch_runs_are_excluded_from_savings() {
    let rows = [
        (
            "watch first, error second",
            "version = 1\n[[rule]]\nid = \"w\"\nengine = \"ruff\"\ncheck = \"F841\"\nseverity = \"watch\"\nfix = \"Remove variable.\"\n\
             [[rule]]\nid = \"e\"\nengine = \"ruff\"\ncheck = \"F401\"\nfix = \"Remove import.\"\n",
            "e", Some(400), 1, 100,
            serde_json::json!([{"rule":"e", "engine":"ruff", "chars":400}]),
        ),
        (
            "watch rules only",
            "version = 1\n[[rule]]\nid = \"w\"\nengine = \"ruff\"\ncheck = \"F841\"\nseverity = \"watch\"\nfix = \"Remove variable.\"\n\
             [[rule]]\nid = \"v\"\nengine = \"ruff\"\ncheck = \"F401\"\nseverity = \"watch\"\nfix = \"Remove import.\"\n",
            "v", None, 0, 0, serde_json::json!([]),
        ),
    ];
    for (name, text, second, chars, engine_runs, baseline_tokens, counted) in rows {
        let home = Home::new();
        let home_path = || Some(home.0.clone());
        let read = |_: &Path| Ok(RuleFile::parse(text, Path::new("/repo")).unwrap());
        let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
            checked(vec![run("w", Engine::Ruff, None), run(second, Engine::Ruff, chars)])
        };
        let repo = ports_fakes::FakeRepo::new();
        let files = ports_fakes::FakeFiles::new();
        let clock = ports_fakes::FakeClock::new(1_795_680_000);
        let w = CheckWorld {
            home: &home_path, now: &|| 1795680000, rev_parse: &three_commits, read: &read,
            env: &|name| (name == "CODETEAM_SESSION").then(|| "test-session".to_string()),
            run_rules: &runs,
            build_report: &|r, o, b, n, c| report::build_report_with_no_files_checked(
                r, o, b, n, c, &report::ReportPorts { repo: &repo, files: &files, clock: &clock },
            ),
            ..world()
        };
        let (code, out, err) = check(&CheckArgs::default(), &w);
        assert_eq!((code, err.as_str()), (0, ""), "{name}");
        assert_eq!(out.starts_with("[cctao] tokens saved"), engine_runs == 1, "{name}: {out}");
        if engine_runs == 1 {
            assert_eq!(fs::read_to_string(log(&home)).unwrap().lines().count(), 1, "{name}");
        } else {
            assert!(!log(&home).exists(), "{name}");
        }
        let (code, out, err) = check(&CheckArgs { json: true, ..CheckArgs::default() }, &w);
        assert_eq!((code, err.as_str()), (0, ""), "{name}");
        let (_, saved) = printed_body(&out);
        assert_eq!(saved["engine_runs"], engine_runs, "{name}");
        assert_eq!(saved["baseline_tokens"], baseline_tokens, "{name}");
        assert_eq!(saved["counted"], counted, "{name}");
        if engine_runs == 1 {
            assert_eq!(fs::read_to_string(log(&home)).unwrap().lines().count(), 2, "{name}");
        } else {
            assert!(!log(&home).exists(), "{name}");
        }
    }
}

#[test]
fn a_check_appends_one_telemetry_line_named_after_the_root_and_prints_the_same() {
    let home = Home::new();
    let home_path = || Some(home.0.clone());
    let git = |top: &Path, rev: &str| {
        assert_eq!(top, Path::new("/repo"));
        let id = match rev {
            "HEAD" => "a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1",
            "HEAD~1" => "b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2",
            "HEAD~2" => "c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3",
            "HEAD~3" => "d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4",
            "main" => "e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5",
            _ => return Ok(None),
        };
        Ok(Oid::parse(id))
    };
    let args = CheckArgs {
        base: Some("main".to_string()),
        kind: Some(Kind::Security),
        paths: vec![PathBuf::from("src/a.py")],
        ..CheckArgs::default()
    };
    let w = CheckWorld {
        now: &|| 1795680000,
        toplevel: &|_| Ok(PathBuf::from("/repo")),
        rev_parse: &git,
        approvals: &|_, _, _, _| Ok(report::ApprovalCheck::default()),
        ..world()
    };
    let without_home = check(&args, &w);
    let with_home = check(&args, &CheckWorld { home: &home_path, ..w });
    assert_eq!(with_home, without_home);
    let dir = home.0.join(".local/state/cctao/telemetry");
    let names: Vec<_> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names, ["d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4.jsonl"]);
    let version = crate::output::version_after_name(env!("CARGO_PKG_VERSION"), env!("CCTAO_COMMIT"));
    assert_eq!(fs::read_to_string(dir.join(&names[0])).unwrap(), format!(concat!(
        "{{\"format\":1,\"time\":\"2026-11-26T08:00:00Z\",\"version\":\"{}\",\"folder\":\"/repo\",",
        "\"head\":\"a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1\",\"base\":\"e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5\",",
        "\"base_mode\":\"compare\",\"kind\":\"security\",\"paths\":[\"src/a.py\"],\"exit\":0,\"engines\":[],\"rules\":[]}}\n"
    ), version));
}
