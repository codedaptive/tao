// codechi:test zit
use crate::entry::TempDir;
use crate::host::Host;
use crate::ruff::{silenced_by_settings_with, SettingsSilenced, SilencerSource};
use crate::types::{CheckedRules, RuleRun};
use procio::{Cmd, Output, ProcError};
use rules::{Engine, RuleFile, RuleOutcome};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

#[test]
fn silenced_by_settings_counts_only_hits_attributed_to_applicable_settings() {
    let rows = [
        ("project preference", "project", "[lint]\nignore = ['E741']\n", "E7", "params = { ignore = ['E711'] }\n", false, vec![(SilencerSource::Project, "lint.ignore", "E741"), (SilencerSource::Tao, "ignore", "E711")]),
        ("tao preference", "tao", "[lint]\nignore = ['E741']\n", "E7", "params = { ignore = ['E711'] }\n", false, vec![(SilencerSource::Tao, "ignore", "E711")]),
        ("per-file glob", "project", "[lint.per-file-ignores]\n'tests/*' = ['F401']\n", "F401", "", true, vec![(SilencerSource::Project, "lint.per-file-ignores", "tests/*")]),
        ("no silencers", "project", "[lint]\nselect = ['E7']\n", "E7", "", false, vec![]),
    ];
    for (name, preference, settings, check, params, per_file, entries) in rows {
        let root = TempDir::write(&host::Disk, "silenced-settings", "ruff.toml", settings).unwrap();
        let repo = std::fs::canonicalize(&root.path).unwrap();
        let rule_file = Path::new("tao.toml");
        let text = format!("version = 1\nsettings_win = '{preference}'\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = '{check}'\nfix = 'f'\n{params}");
        let file = RuleFile::parse(&text, Path::new(".")).unwrap();
        let checked = CheckedRules { runs: vec![RuleRun::new("r".into(), Engine::Ruff, RuleOutcome::Findings(vec![]), Some(0))], engines: vec![] };
        let seen = RefCell::new(Vec::<Cmd>::new());
        let run = |cmd: &Cmd| {
            assert_ne!(name, "no silencers", "{name}: unexpected run");
            seen.borrow_mut().push(cmd.clone());
            let glob_run = cmd.args.iter().any(|arg| arg.to_string_lossy().starts_with("--config=lint.per-file-ignores = "));
            let diagnostics = if glob_run { vec![] } else if per_file {
                vec![("F401", "tests/test_a.py", 1, "unused import")]
            } else {
                vec![("E741", "main.py", 1, "ambiguous name"), ("E711", "main.py", 2, "none comparison")]
            };
            let json: Vec<_> = diagnostics.into_iter().map(|(code, path, row, message)| serde_json::json!({
                "code": code, "filename": repo.join(path), "location": {"row": row, "column": 1}, "message": message
            })).collect();
            Ok(Output { code: Some(1), stdout: serde_json::to_vec(&json).unwrap(), stderr: vec![] })
        };
        let host = Host { ports: crate::disk_ports::disk_ports(), run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
        let got = silenced_by_settings_with(&file, rule_file, &repo, &[], &checked, &host).unwrap();
        let expected: Vec<_> = entries.into_iter().map(|(source, setting, entry)| SettingsSilenced {
            source, file: if source == SilencerSource::Project { repo.join("ruff.toml") } else { PathBuf::from("tao.toml") },
            setting: setting.into(), entry: entry.into(), rule: "r".into(), silenced: 1,
        }).collect();
        assert_eq!(got, expected, "{name}");
        let commands = seen.into_inner();
        assert_eq!(commands.len(), if name == "no silencers" { 0 } else if per_file { 2 } else { 1 }, "{name}");
        if per_file {
            assert!(commands[1].args.contains(&"--config=lint.per-file-ignores = {\"tests/*\" = [\"ALL\"]}".into()), "{name}");
            assert!(commands[1].args.contains(&"--select=F401".into()), "{name}");
        }
    }
}

#[test]
fn silenced_by_settings_reports_failed_or_unreadable_runs() {
    for (name, spawn, expected) in [
        ("spawn error", true, "ruff: could not run: permission denied"),
        ("not json", false, "ruff printed no JSON findings: not JSON"),
    ] {
        let root = TempDir::write(&host::Disk, "silenced-settings-error", "ruff.toml", "[lint]\nignore = ['E741']\n").unwrap();
        let repo = std::fs::canonicalize(&root.path).unwrap();
        let file = RuleFile::parse("version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E7'\nfix = 'f'\n", Path::new(".")).unwrap();
        let checked = CheckedRules { runs: vec![RuleRun::new("r".into(), Engine::Ruff, RuleOutcome::Findings(vec![]), Some(0))], engines: vec![] };
        let run = |_: &Cmd| if spawn {
            Err(ProcError::Spawn { program: "ruff".into(), io: std::io::Error::other("permission denied") })
        } else {
            Ok(Output { code: Some(1), stdout: b"not JSON".to_vec(), stderr: vec![] })
        };
        let host = Host { ports: crate::disk_ports::disk_ports(), run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
        assert_eq!(silenced_by_settings_with(&file, Path::new("tao.toml"), &repo, &[], &checked, &host).err().as_deref(), Some(expected), "{name}");
    }
}
