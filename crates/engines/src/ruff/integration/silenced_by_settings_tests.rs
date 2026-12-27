// codechi:test zit
use crate::entry::TempDir;
use crate::host::Host;
use crate::ruff::{silenced_by_settings_with, SettingsSilenced, SilencerSource};
use crate::types::{CheckedRules, RuleRun};
use procio::{Cmd, Output, ProcError};
use rules::{Engine, RuleFile, RuleOutcome};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

fn grouped_comparisons(fail_second: bool) -> (Result<Vec<SettingsSilenced>, String>, Vec<Cmd>) {
    let settings = "[lint]\nignore = ['E741']\n";
    let root = TempDir::write(&host::Disk, "silenced-groups", "z.toml", settings).unwrap();
    let repo = std::fs::canonicalize(&root.path).unwrap();
    std::fs::write(repo.join("a.toml"), settings).unwrap();
    let text = "version = 1\nsettings_win = 'project'\n[[rule]]\nid = 'z'\nengine = 'ruff'\ncheck = 'E7'\nfix = 'f'\nparams = { ignore = ['E711'] }\n";
    let mut file = RuleFile::parse(text, Path::new(".")).unwrap();
    file.rules[0].config = Some("z.toml".into());
    for (id, config, check) in [("a", Some("a.toml"), "E7"), ("shared", Some("z.toml"), "F401"), ("isolated", None, "E711")] {
        let mut rule = rules::Rule::new(id, Engine::Ruff, check);
        rule.config = config.map(Into::into);
        file.rules.push(rule);
    }
    let runs = file.rules.iter().map(|rule| RuleRun::new(rule.id.clone(), Engine::Ruff, RuleOutcome::Findings(vec![]), Some(0))).collect();
    let checked = CheckedRules { runs, engines: vec![] };
    let seen = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        seen.borrow_mut().push(cmd.clone());
        if fail_second && seen.borrow().len() == 2 {
            return Err(ProcError::Spawn { program: "ruff".into(), io: std::io::Error::other("second group failed") });
        }
        let json = serde_json::json!([
            {"code":"E741", "filename":repo.join("main.py"), "location":{"row":1,"column":1}, "message":"ambiguous name"},
            {"code":"E711", "filename":repo.join("main.py"), "location":{"row":2,"column":1}, "message":"none comparison"}
        ]);
        Ok(Output { code: Some(1), stdout: serde_json::to_vec(&json).unwrap(), stderr: vec![] })
    };
    let host = Host { ports: crate::disk_ports::disk_ports(), run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    let result = silenced_by_settings_with(&file, Path::new("tao.toml"), &repo, &[], &checked, &host);
    (result, seen.into_inner())
}

#[test]
fn silenced_by_settings_counts_only_hits_attributed_to_applicable_settings() {
    let rows = [
        ("project preference", "project", "[lint]\nignore = ['E741']\n", "E7", "params = { ignore = ['E711'] }\n", false, vec![(SilencerSource::Project, "lint.ignore", "E741"), (SilencerSource::Tao, "ignore", "E711")]),
        ("tao preference", "tao", "[lint]\nignore = ['E741']\n", "E7", "params = { ignore = ['E711'] }\n", false, vec![(SilencerSource::Tao, "ignore", "E711")]),
        ("per-file glob", "project", "[lint.per-file-ignores]\n'tests/*' = ['F401']\n", "F401", "", true, vec![(SilencerSource::Project, "lint.per-file-ignores", "tests/*")]),
        ("no silencers", "project", "[lint]\nselect = ['E7']\n", "E7", "", false, vec![]),
        ("restricted paths", "project", "[lint]\nignore = ['E741', 'E711']\n", "E7", "", false, vec![(SilencerSource::Project, "lint.ignore", "E741")]),
        ("other engine", "project", "[lint]\nignore = ['E741']\n", "E7", "", false, vec![]),
        ("incomplete check", "project", "[lint]\nignore = ['E741']\n", "E7", "", false, vec![]),
    ];
    for (name, preference, settings, check, params, per_file, entries) in rows {
        let root = TempDir::write(&host::Disk, "silenced-settings", "ruff.toml", settings).unwrap();
        let repo = std::fs::canonicalize(&root.path).unwrap();
        let rule_file = Path::new("tao.toml");
        let text = format!("version = 1\nsettings_win = '{preference}'\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = '{check}'\nfix = 'f'\n{params}");
        let mut file = RuleFile::parse(&text, Path::new(".")).unwrap();
        if name == "other engine" {
            file.rules[0].engine = Engine::Clippy;
        }
        let runs = if name == "incomplete check" { vec![] } else {
            vec![RuleRun::new("r".into(), file.rules[0].engine, RuleOutcome::Findings(vec![]), Some(0))]
        };
        let checked = CheckedRules { runs, engines: vec![] };
        let only = if name == "restricted paths" { vec![rules::RelPath::new("main.py")] } else { vec![] };
        let seen = RefCell::new(Vec::<Cmd>::new());
        let run = |cmd: &Cmd| {
            assert_ne!(name, "no silencers", "{name}: unexpected run");
            seen.borrow_mut().push(cmd.clone());
            let glob_run = cmd.args.iter().any(|arg| arg.to_string_lossy().starts_with("--config=lint.per-file-ignores = "));
            let diagnostics = if glob_run { vec![] } else if per_file {
                vec![("F401", "tests/test_a.py", 1, "unused import")]
            } else {
                let second = if only.is_empty() { "main.py" } else { "other.py" };
                vec![("E741", "main.py", 1, "ambiguous name"), ("E711", second, 2, "none comparison")]
            };
            let json: Vec<_> = diagnostics.into_iter().map(|(code, path, row, message)| serde_json::json!({
                "code": code, "filename": repo.join(path), "location": {"row": row, "column": 1}, "message": message
            })).collect();
            Ok(Output { code: Some(1), stdout: serde_json::to_vec(&json).unwrap(), stderr: vec![] })
        };
        let host = Host { ports: crate::disk_ports::disk_ports(), run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
        let got = silenced_by_settings_with(&file, rule_file, &repo, &only, &checked, &host).unwrap();
        let expected: Vec<_> = entries.into_iter().map(|(source, setting, entry)| SettingsSilenced {
            source, file: if source == SilencerSource::Project { repo.join("ruff.toml") } else { PathBuf::from("tao.toml") },
            setting: setting.into(), entry: entry.into(), rule: "r".into(), silenced: 1,
        }).collect();
        assert_eq!(got, expected, "{name}");
        let commands = seen.into_inner();
        assert_eq!(commands.len(), usize::from(!expected.is_empty()) + usize::from(per_file), "{name}");
        if per_file {
            assert!(commands[1].args.contains(&"--config=lint.per-file-ignores = {\"tests/*\" = [\"ALL\"]}".into()), "{name}");
            assert!(commands[1].args.contains(&"--select=F401".into()), "{name}");
        }
    }
    let (result, commands) = grouped_comparisons(false);
    assert_eq!(commands.len(), 3, "settings groups");
    for (cmd, selection, isolated) in [
        (&commands[0], "--select=E7,F401", false),
        (&commands[1], "--select=E7", false),
        (&commands[2], "--select=E711", true),
    ] {
        assert!(cmd.args.contains(&selection.into()), "settings groups: {cmd:?}");
        assert_eq!(cmd.args.contains(&"--isolated".into()), isolated, "settings groups: {cmd:?}");
    }
    let entries = result.unwrap();
    let order: Vec<_> = entries.iter().map(|entry| (entry.source, entry.rule.as_str(), entry.entry.as_str())).collect();
    assert_eq!(order, [
        (SilencerSource::Project, "z", "E741"), (SilencerSource::Project, "a", "E741"),
        (SilencerSource::Tao, "z", "E711"), (SilencerSource::Tao, "a", "E711"), (SilencerSource::Tao, "isolated", "E711"),
    ], "source order across groups");
}

#[test]
fn silenced_by_settings_reports_failed_or_unreadable_runs() {
    for (name, spawn, expected) in [
        ("spawn error", true, "ruff: could not run: permission denied"),
        ("not json", false, "ruff printed no JSON findings: not JSON"),
        ("missing folder", false, "no such file or folder"),
        ("later group", false, "ruff: could not run: second group failed"),
    ] {
        if name == "later group" {
            let (result, commands) = grouped_comparisons(true);
            assert_eq!(commands.len(), 2, "{name}");
            assert_eq!(result, Err(expected.into()), "{name}");
            continue;
        }
        let root = TempDir::write(&host::Disk, "silenced-settings-error", "ruff.toml", "[lint]\nignore = ['E741']\n").unwrap();
        let repo = std::fs::canonicalize(&root.path).unwrap();
        let mut file = RuleFile::parse("version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E7'\nfix = 'f'\n", Path::new(".")).unwrap();
        let expected = if name == "missing folder" {
            file.folder = "gone".into();
            format!("cannot resolve the rule file's folder {}: {expected}", repo.join("gone").display())
        } else {
            expected.to_string()
        };
        let checked = CheckedRules { runs: vec![RuleRun::new("r".into(), Engine::Ruff, RuleOutcome::Findings(vec![]), Some(0))], engines: vec![] };
        let run = |_: &Cmd| if spawn {
            Err(ProcError::Spawn { program: "ruff".into(), io: std::io::Error::other("permission denied") })
        } else {
            Ok(Output { code: Some(1), stdout: b"not JSON".to_vec(), stderr: vec![] })
        };
        let host = Host { ports: crate::disk_ports::disk_ports(), run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
        assert_eq!(silenced_by_settings_with(&file, Path::new("tao.toml"), &repo, &[], &checked, &host), Err(expected), "{name}");
    }
}
