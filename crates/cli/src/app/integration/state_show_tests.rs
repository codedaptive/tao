// codechi:test zit
//! State inspection through the app, with test-owned homes.

use crate::app::run_state::run_state;
use crate::args::StateArgs;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, UNIX_EPOCH};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Home(PathBuf);
impl Home {
    fn new() -> Self {
        loop {
            let path = std::env::temp_dir().join(format!(
                "cctao-state-show-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("create HOME: {e}"),
            }
        }
    }
    fn write(&self, relative: &str, contents: &str) -> PathBuf {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, contents).unwrap();
        path
    }
}
impl Drop for Home {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

#[derive(Debug, PartialEq, Eq)]
enum TreeEntry {
    Directory,
    File(Vec<u8>),
    Link(PathBuf),
}

fn tree(root: &Path) -> BTreeMap<PathBuf, TreeEntry> {
    fn visit(root: &Path, path: &Path, entries: &mut BTreeMap<PathBuf, TreeEntry>) {
        let metadata = fs::symlink_metadata(path).unwrap();
        let entry = if metadata.file_type().is_symlink() {
            TreeEntry::Link(fs::read_link(path).unwrap())
        } else if metadata.is_dir() {
            for child in fs::read_dir(path).unwrap() {
                visit(root, &child.unwrap().path(), entries);
            }
            TreeEntry::Directory
        } else {
            TreeEntry::File(fs::read(path).unwrap())
        };
        entries.insert(path.strip_prefix(root).unwrap().to_path_buf(), entry);
    }
    let mut entries = BTreeMap::new();
    visit(root, root, &mut entries);
    entries
}

fn line_with<'a>(text: &'a str, token: &str) -> &'a str {
    text.lines().find(|line| line.contains(token)).unwrap_or_else(|| panic!("missing {token:?} in {text}"))
}

fn has(line: &str, tokens: &[&str]) {
    for token in tokens {
        assert!(line.contains(token), "missing {token:?} in {line:?}");
    }
}

#[test]
fn state_show_reads_home_without_writing() {
    use program_path::joined_parts;

    let cases: Vec<(&str, bool)> = [("populated", false), ("populated", true), ("empty", false), ("empty", true),
        ("off", false), ("off", true)]
        .into_iter()
        .chain(if cfg!(unix) { vec![("link", false), ("link", true)] } else { vec![] })
        .collect();
    for (case, json) in cases {
        let home = Home::new();
        #[cfg(unix)]
        let outside = Home::new();
        let state = joined_parts(&home.0, ".local/state/cctao");
        let config = if case == "off" {
            joined_parts(&home.0, ".config/cctao/config.toml")
        } else {
            joined_parts(&home.0, ".code-chi/cctao.toml")
        };
        if case == "populated" {
            home.write(".local/state/cctao/savings.jsonl", concat!(
                "{\"time\":\"2024-01-01\",\"folder\":\"/first\"}\n",
                "{\"time\":\"2024-02-02\",\"folder\":\"/last\"}\n"));
            home.write(".local/state/cctao/savings.jsonl.1", "old\n");
            home.write(".local/state/cctao/telemetry/alpha.jsonl", "{\"time\":\"2024-03-03\",\"folder\":\"/alpha\"}\n");
            home.write(".local/state/cctao/telemetry/beta.jsonl", "{\"time\":\"2024-04-04\",\"folder\":\"/beta\"}\n");
            let first = home.write(".local/state/cctao/sessions/first.keys", "abc\n");
            let second = home.write(".local/state/cctao/sessions/second.keys", "xyzzy\n");
            OpenOptions::new().write(true).open(first).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(1_577_836_800)).unwrap();
            OpenOptions::new().write(true).open(second).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(1_609_459_200)).unwrap();
            home.write(".local/state/cctao/installed", "ok\n");
        }
        if case == "off" {
            home.write(".config/cctao/config.toml", "state = false\n");
        }
        #[cfg(unix)]
        if case == "link" {
            let target = outside.write("secret", "outside-secret-must-not-appear\n");
            fs::create_dir_all(&state).unwrap();
            std::os::unix::fs::symlink(target, state.join("savings.jsonl")).unwrap();
        }
        let before = tree(&home.0);
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(
            run_state(&StateArgs::Show { json }, Some(&home.0), &host::Disk, &mut out, &mut err),
            0,
            "{case} json={json}"
        );
        assert!(err.is_empty(), "{case} json={json}: {err:?}");
        assert_eq!(tree(&home.0), before, "{case} json={json} changed HOME");
        let text = String::from_utf8(out).unwrap();
        assert!(!text.contains("outside-secret-must-not-appear"), "{case} json={json}");
        if json {
            let value: Value = serde_json::from_str(&text).unwrap();
            let keys = ["state_folder", "recording", "config", "overrides", "savings", "telemetry", "sessions", "installed", "imports", "bound"];
            let positions = keys.map(|key| text.find(&format!("\"{key}\":")).unwrap());
            assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{case}: {text}");
            assert_eq!(value["overrides"], serde_json::json!({"in_force": []}));
            assert_eq!(value["state_folder"], state.to_str().unwrap());
            assert_eq!(value["recording"], case != "off");
            assert_eq!(value["config"]["path"], config.to_str().unwrap());
            assert_eq!(value["config"]["missing"], case != "off");
            assert_eq!(value["bound"]["log_bytes"], 16_777_216);
            assert_eq!(value["bound"]["older_files"], 1);
            assert_eq!(value["bound"]["keys_idle_secs"], 2_592_000);
            assert_eq!(value["savings"]["path"], state.join("savings.jsonl").to_str().unwrap());
            assert_eq!(value["telemetry"]["path"], state.join("telemetry").to_str().unwrap());
            assert_eq!(value["sessions"]["path"], state.join("sessions").to_str().unwrap());
            assert_eq!(value["installed"]["path"], state.join("installed").to_str().unwrap());
            match case {
                "populated" => {
                    assert_eq!(value["savings"]["bytes"], 79);
                    assert_eq!(value["savings"]["lines"], 2);
                    assert_eq!(value["savings"]["older_bytes"], 4);
                    assert_eq!(value["savings"]["last"], serde_json::json!({"time":"2024-02-02", "folder":"/last"}));
                    assert_eq!(value["telemetry"]["repositories"], 2);
                    assert_eq!(value["telemetry"]["bytes"], 79);
                    let files = value["telemetry"]["files"].as_array().unwrap();
                    assert_eq!(files.len(), 2);
                    for (index, root, bytes, time, folder) in [(0, "alpha", 40, "2024-03-03", "/alpha"), (1, "beta", 39, "2024-04-04", "/beta")] {
                        assert_eq!(files[index]["path"], joined_parts(&state, &format!("telemetry/{root}.jsonl")).to_str().unwrap());
                        assert_eq!(files[index]["bytes"], bytes);
                        assert_eq!(files[index]["lines"], 1);
                        assert_eq!(files[index]["last"], serde_json::json!({"time":time, "folder":folder}));
                    }
                    assert_eq!(value["sessions"]["files"], 2);
                    assert_eq!(value["sessions"]["bytes"], 10);
                    assert_eq!(value["sessions"]["oldest"], "2020-01-01");
                    assert_eq!(value["installed"]["bytes"], 3);
                }
                "empty" => {
                    assert!(value["savings"]["bytes"].is_null());
                    assert!(value["telemetry"]["repositories"].is_null());
                    assert!(value["sessions"]["files"].is_null());
                    assert!(value["installed"]["bytes"].is_null());
                }
                "link" => assert_eq!(value["savings"]["not_read"], "is a symbolic link (override: records_through_links)"),
                _ => {}
            }
            continue;
        }
        let recording = if case == "off" { "recording: off (turn on: cctao state on)" }
            else { "recording: on (turn off: cctao state off)" };
        assert!(text.lines().any(|line| line == recording), "{case}: {text}");
        assert!(text.lines().any(|line| line == "bound: each log 16 MiB, one older file kept; keys files unchanged for 30 days removed"));
        has(line_with(&text, "state folder:"), &[state.to_str().unwrap()]);
        assert_eq!(line_with(&text, "overrides:"), "overrides: none");
        let config_line = line_with(&text, "config:");
        has(config_line, &[config.to_str().unwrap()]);
        if case != "off" { has(config_line, &["(missing: defaults)"]); }
        match case {
            "populated" => {
                has(line_with(&text, "savings log:"), &[state.join("savings.jsonl").to_str().unwrap(), "2 lines", "79 B", "older 4 B", "last 2024-02-02"]);
                has(line_with(&text, "telemetry:"), &[state.join("telemetry").to_str().unwrap(), "2 repositories", "79 B"]);
                has(line_with(&text, "alpha  "), &["1 lines", "40 B", "last 2024-03-03", "/alpha"]);
                has(line_with(&text, "beta  "), &["1 lines", "39 B", "last 2024-04-04", "/beta"]);
                has(line_with(&text, "session keys:"), &[state.join("sessions").to_str().unwrap(), "2 files", "10 B", "oldest 2020-01-01"]);
                has(line_with(&text, "install record:"), &[state.join("installed").to_str().unwrap()]);
            }
            "empty" => for (label, path) in [("savings log:", "savings.jsonl"), ("telemetry:", "telemetry"), ("session keys:", "sessions"), ("install record:", "installed")] {
                has(line_with(&text, label), &[state.join(path).to_str().unwrap(), "(none)"]);
            },
            "link" => has(line_with(&text, "savings log:"), &[state.join("savings.jsonl").to_str().unwrap(), "(not read: is a symbolic link (override: records_through_links))"]),
            _ => {}
        }
    }
}

#[test]
fn state_show_override_settings() {
    for (name, config, expected_line, expected_error) in [
        ("unknown setting", "[refusal_overrides]\nnope = true\n", "overrides: none", Some("[refusal_overrides] nope: not a setting of the user's config")),
        ("records setting", "[refusal_overrides]\nrecords_through_links = true\n", "overrides: records_through_links", None),
    ] {
        let home = Home::new();
        home.write(".config/cctao/config.toml", config);
        let config_path = home.0.join(".config").join("cctao").join("config.toml");
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(run_state(&StateArgs::Show { json: false }, Some(&home.0), &host::Disk, &mut out, &mut err), 0, "{name}");
        let text = String::from_utf8(out).unwrap();
        assert_eq!(line_with(&text, "overrides:"), expected_line, "{name}");
        let expected = expected_error.map_or(String::new(), |why| format!("cctao: {}: {why}\n", config_path.display()));
        assert_eq!(String::from_utf8(err).unwrap(), expected, "{name}");
    }
}
