// codechi:test zut
use super::{merged_cmd, ProjectSettings, RuffMerge, Silencer, SilencerSource};
use crate::ruff::StrippedCopy;
use ports_fakes::FakeFiles;
use rules::{RelPath, RuleFile, SettingsWin};
use std::ffi::OsString;
use std::path::{Path, PathBuf, MAIN_SEPARATOR_STR};

fn silencer(source: SilencerSource, selector: &str) -> Silencer {
    Silencer { source, file: None, setting: "ignore".into(), glob: None, selectors: vec![selector.into()] }
}

#[test]
fn merged_cmd_selects_each_rules_settings_and_builds_its_run() {
    let folder = Path::new(MAIN_SEPARATOR_STR).join("repo").join("sub");
    let up = Path::new(".").join("..").display().to_string();
    let sub = Path::new(".").join("sub");
    let down = sub.display().to_string();
    let first = format!("--config={}", folder.join("cfg").join("one.toml").display());
    let rows: [(&str, Option<&str>, Option<&str>, bool, bool, bool, bool, &[&str], &[&str], &str, &[&str]); 11] = [
        ("isolated with Tao ignore", None, None, false, true, false, false, &[], &[], "/repo/sub", &["check", "--no-cache", "--output-format", "json", "--ignore-noqa", "--isolated", "--select=E711", r#"--config=lint.extend-per-file-ignores = {"*" = ["E741"]}"#, "."]),
        ("isolated", None, None, false, false, false, false, &[], &[], "/repo/sub", &["check", "--no-cache", "--output-format", "json", "--ignore-noqa", "--isolated", "--select=E711", "."]),
        ("own config without selectors", Some("cfg/one.toml"), None, false, false, false, false, &[], &[], "/repo/sub/cfg", &["check", "--no-cache", "--output-format", "json", "--ignore-noqa", &first, "--select=E711", &up]),
        ("found selectors", None, Some("/repo/ruff.toml"), true, false, false, false, &[], &[], "/repo", &["check", "--no-cache", "--output-format", "json", "--ignore-noqa", "--config=/repo/ruff.toml", "--extend-select=E711", &down]),
        ("both ignores", None, Some("/repo/ruff.toml"), true, true, false, false, &[], &[], "/repo", &["check", "--no-cache", "--output-format", "json", "--ignore-noqa", "--config=/repo/ruff.toml", "--extend-select=E711", "--config=lint.extend-per-file-ignores = {\"*\" = [\"F401\", \"E741\"]}", &down]),
        ("tao stripped", None, Some("/repo/ruff.toml"), true, true, true, false, &[], &[], "/repo", &["check", "--no-cache", "--output-format", "json", "--ignore-noqa", "--config=/temp/copy.toml", "--extend-select=E711", "--config=lint.extend-per-file-ignores = {\"*\" = [\"E741\"]}", &down]),
        ("settings error", None, Some("/repo/ruff.toml"), false, false, false, true, &[], &[], "/repo", &["check", "--no-cache", "--output-format", "json", "--ignore-noqa", "--select=E711", "--config=/repo/ruff.toml", &down]),
        ("narrowed", None, Some("/repo/ruff.toml"), true, false, false, false, &["src/a.py"], &[], "/repo", &["check", "--no-cache", "--output-format", "json", "--ignore-noqa", "--config=/repo/ruff.toml", "--extend-select=E711", "--force-exclude", &sub.join("./src").display().to_string()]),
        ("threshold", None, Some("/repo/ruff.toml"), true, false, false, false, &[], &["--config=lint.mccabe.max-complexity=7"], "/repo", &["check", "--no-cache", "--output-format", "json", "--ignore-noqa", "--config=/repo/ruff.toml", "--extend-select=E711", "--config=lint.mccabe.max-complexity=7", &down]),
        ("own selectors are not project selectors", Some("cfg/one.toml"), Some("/repo/ruff.toml"), true, false, false, false, &[], &[], "/repo/sub/cfg", &["check", "--no-cache", "--output-format", "json", "--ignore-noqa", &first, "--select=E711", &up]),
        ("second own config", Some("other/two.toml"), Some("/repo/ruff.toml"), true, false, false, false, &[], &[], "/repo/sub/other", &["check", "--no-cache", "--output-format", "json", "--ignore-noqa", &format!("--config={}", folder.join("other").join("two.toml").display()), "--select=E711", &up]),
    ];
    for (name, config, found, selectors, ignores, tao, error, only, threshold, cwd, args) in rows {
        let extra = config.map(|p| format!("config = '{p}'\n")).unwrap_or_default();
        let text = format!("version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\n{extra}");
        let rule = RuleFile::parse(&text, Path::new(".")).unwrap().rules.remove(0);
        let selected = config.map(|p| Path::new("/repo/sub").join(p)).or_else(|| found.map(PathBuf::from));
        let settings = selected.as_ref().map(|p| (p.clone(), if error { Err("unreadable".into()) } else { Ok(ProjectSettings { path: p.clone(), chain: vec![p.clone()], selectors: if selectors { vec!["F".into()] } else { vec![] }, silencers: if ignores { vec![silencer(SilencerSource::Project, "F401")] } else { vec![] } }) })).into_iter().collect();
        let files = FakeFiles::new();
        let stripped = if tao { vec![(selected.unwrap(), Ok(StrippedCopy { path: "/temp/copy.toml".into(), folder: "/temp/not-present".into(), files: &files }))] } else { vec![] };
        let merge = RuffMerge { texts: vec![], unreadable: vec![], settings_win: if tao { SettingsWin::Tao } else { SettingsWin::Project }, tao: if ignores { vec![silencer(SilencerSource::Tao, "E741")] } else { vec![] }, tao_checks: vec![], found: found.map(PathBuf::from), settings, stripped };
        let only: Vec<RelPath> = only.iter().map(|p| RelPath::new(p)).collect();
        let threshold: Vec<OsString> = threshold.iter().map(OsString::from).collect();
        let (mut cmd, paths) = merged_cmd(&rule, Path::new("/repo/sub"), &only, &merge, &threshold, &ports_fakes::FakeFiles::new()).unwrap();
        cmd.args.extend(paths);
        assert_eq!(cmd.program, OsString::from("ruff"), "{name}");
        assert_eq!(cmd.cwd, Some(PathBuf::from(cwd)), "{name}");
        assert_eq!(cmd.args, args.iter().map(OsString::from).collect::<Vec<_>>(), "{name}");
    }
    let rule = RuleFile::parse("version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\n", Path::new(".")).unwrap().rules.remove(0);
    let key = PathBuf::from("/repo/sub/../ruff.toml");
    let path = PathBuf::from("/repo/ruff.toml");
    let settings = ProjectSettings { path: path.clone(), chain: vec![path.clone()], selectors: vec![], silencers: vec![silencer(SilencerSource::Project, "F401")] };
    let mut merge = RuffMerge { texts: vec![], unreadable: vec![],
        settings_win: SettingsWin::Tao,
        tao: vec![],
        tao_checks: vec![],
        found: Some(key.clone()),
        settings: vec![(key.clone(), Ok(settings))],
        stripped: vec![(key, Err("disk full".into()))],
    };
    assert_eq!(
        merged_cmd(&rule, Path::new("/repo/sub"), &[], &merge, &[], &ports_fakes::FakeFiles::new()).err().as_deref(),
        Some("cannot make the stripped copy of the ruff settings /repo/ruff.toml: disk full"),
        "stripped copy error"
    );
    merge.stripped.clear();
    assert_eq!(
        merged_cmd(&rule, Path::new("/repo/sub"), &[], &merge, &[], &ports_fakes::FakeFiles::new()).err().as_deref(),
        Some("cannot make the stripped copy of the ruff settings /repo/ruff.toml: it was not made"),
        "missing stripped copy"
    );
}

#[cfg(windows)]
#[test]
fn merged_cmd_strips_verbatim_disk_from_config() {
    let folder = Path::new(r"\\?\C:\repo");
    let text = "version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'F401'\nfix = 'f'\n";
    let rule = RuleFile::parse(text, folder).unwrap().rules.remove(0);
    let path = folder.join("ruff.toml");
    let settings = ProjectSettings { path: path.clone(), chain: vec![path.clone()], selectors: vec![], silencers: vec![] };
    for (name, read) in [("read", Ok(settings)), ("unread", Err("unreadable".into()))] {
        let merge = RuffMerge { texts: vec![], unreadable: vec![],
            settings_win: SettingsWin::Project,
            found: Some(path.clone()),
            settings: vec![(path.clone(), read)],
            tao: vec![],
            tao_checks: vec![],
            stripped: vec![],
        };
        let (cmd, _) = merged_cmd(&rule, folder, &[], &merge, &[], &FakeFiles::new()).unwrap();
        assert!(cmd.args.contains(&OsString::from(r"--config=C:\repo\ruff.toml")), "{name}: {:?}", cmd.args);
    }
}

#[cfg(windows)]
#[test]
fn merged_cmd_refuses_only_globs_needing_a_cross_drive_rewrite() {
    let folder = Path::new(r"C:\repo");
    let text = "version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'F401'\nfix = 'f'\n";
    let rule = RuleFile::parse(text, folder).unwrap().rules.remove(0);
    let rows = [
        (r"D:\cfg\ruff.toml", "tests/*", Some(r#"cannot rewrite per_file_ignores glob "tests/*" from C:\repo to D:\cfg: they are on different drives or shares"#)),
        (r"\\server\share\cfg\ruff.toml", "tests/*", Some(r#"cannot rewrite per_file_ignores glob "tests/*" from C:\repo to \\server\share\cfg: they are on different drives or shares"#)),
        (r"D:\cfg\ruff.toml", "*.pyi", None),
        (r"D:\cfg\ruff.toml", "/abs/*", None),
        (r"\\server\share\cfg\ruff.toml", "/abs/*", None),
    ];
    for (settings_path, glob, expected) in rows {
        let path = PathBuf::from(settings_path);
        let mut settings = ProjectSettings { path: path.clone(), chain: vec![path.clone()], selectors: vec![], silencers: vec![] };
        let mut tao = vec![Silencer { source: SilencerSource::Tao, file: None, setting: "per_file_ignores".into(), glob: Some(glob.into()), selectors: vec!["F401".into()] }];
        if expected.is_some() {
            settings.silencers.push(silencer(SilencerSource::Project, "E501"));
            tao.push(Silencer { glob: Some("later/*".into()), ..tao[0].clone() });
        }
        let mut merge = RuffMerge { texts: vec![], unreadable: vec![],
            settings_win: SettingsWin::Tao,
            found: Some(path.clone()),
            settings: vec![(path.clone(), Ok(settings))],
            tao,
            tao_checks: vec![],
            stripped: vec![],
        };
        let result = merged_cmd(&rule, folder, &[], &merge, &[], &FakeFiles::new());
        if let Some(reason) = expected {
            assert_eq!(result.err().as_deref(), Some(reason), "{settings_path}: {glob}");
            merge.settings = vec![(path, Err("unreadable".into()))];
            merge.settings_win = SettingsWin::Project;
            let unread = merged_cmd(&rule, folder, &[], &merge, &[], &FakeFiles::new());
            assert_eq!(unread.err().as_deref(), Some(reason), "unread {settings_path}: {glob}");
        } else {
            let arg = format!(r#"--config=lint.extend-per-file-ignores = {{"{glob}" = ["F401"]}}"#);
            assert!(result.unwrap().0.args.contains(&OsString::from(arg)), "{settings_path}: {glob}");
        }
    }
}

#[test]
fn merged_cmd_rebases_tao_globs_and_refuses_unreadable_settings() {
    let repo = Path::new(MAIN_SEPARATOR_STR).join("repo");
    let own_config = repo.join("sub").join("cfg").join("one.toml").display().to_string();
    let parent = repo.join("ruff.toml").display().to_string();
    let settings_error_parent = format!("cannot make the stripped copy of the ruff settings {parent}: unreadable");
    let settings_error_own = format!("cannot make the stripped copy of the ruff settings {own_config}: unreadable");
    let rows = [
        ("ruff-project keeps project settings", "ruff-project", None, true, true, false, "tests/*", Ok(("/repo", "/repo/ruff.toml", "sub/tests/*"))),
        ("tao relative", "r", None, true, false, false, "tests/*", Ok(("/repo", "/repo/ruff.toml", "sub/tests/*"))),
        ("tao slashless", "r", None, true, false, false, "*.pyi", Ok(("/repo", "/repo/ruff.toml", "*.pyi"))),
        ("tao star", "r", None, true, false, false, "*", Ok(("/repo", "/repo/ruff.toml", "*"))),
        ("project relative", "r", None, false, false, false, "tests/*", Ok(("/repo", "/repo/ruff.toml", "sub/tests/*"))),
        ("tao stripped", "r", None, true, true, false, "tests/*", Ok(("/repo", "/temp/copy.toml", "sub/tests/*"))),
        ("own config", "r", Some("cfg/one.toml"), true, false, false, "tests/*", Ok(("/repo/sub/cfg", own_config.as_str(), "../tests/*"))),
        ("parent config", "r", Some("../ruff.toml"), false, false, false, "tests/*", Ok(("/repo", parent.as_str(), "sub/tests/*"))),
        ("parent settings error, not unreadable", "r", Some("../ruff.toml"), true, false, true, "tests/*", Err(settings_error_parent.as_str())),
        ("found settings error, not unreadable", "r", None, true, false, true, "tests/*", Err("cannot make the stripped copy of the ruff settings /repo/ruff.toml: unreadable")),
        ("own settings error, not unreadable", "r", Some("cfg/one.toml"), true, false, true, "tests/*", Err(settings_error_own.as_str())),
        ("injected found", "r", None, true, false, true, "tests/*", Err("bare unreadable reason")),
        ("injected own", "r", Some("cfg/one.toml"), true, false, true, "tests/*", Err("bare unreadable reason")),
        ("injected parent", "r", Some("../ruff.toml"), true, false, true, "tests/*", Err("bare unreadable reason")),
        ("not read", "r", None, true, false, false, "tests/*", Err("cannot make the stripped copy of the ruff settings /repo/ruff.toml: it was not read")),
        ("ruff-project unreadable", "ruff-project", None, true, false, true, "tests/*", Ok(("/repo", "/repo/ruff.toml", "sub/tests/*"))),
        ("project wins, own config unreadable", "r", Some("../ruff.toml"), false, false, true, "tests/*", Ok(("/repo", parent.as_str(), "sub/tests/*"))),
    ];
    let mut failed = Vec::new();
    for (name, id, own, tao, project_silencer, unreadable, glob, expected) in rows {
        let case = std::panic::catch_unwind(|| {
            let config = own.map(|value| format!("config = '{value}'\n")).unwrap_or_default();
            let text = format!("version = 1\n[[rule]]\nid = '{id}'\nengine = 'ruff'\ncheck = 'F401'\nfix = 'f'\n{config}");
            let rule = RuleFile::parse(&text, Path::new(".")).unwrap().rules.remove(0);
            let path = match own {
                Some("../ruff.toml") => PathBuf::from(&parent),
                Some(_) => PathBuf::from(&own_config),
                None => PathBuf::from("/repo/ruff.toml"),
            };
            let settings = ProjectSettings { path: path.clone(), chain: vec![path.clone()], selectors: vec![], silencers: if project_silencer { vec![silencer(SilencerSource::Project, "E501")] } else { vec![] } };
            let files = FakeFiles::new();
            let merge = RuffMerge { texts: vec![], unreadable: if name.starts_with("injected ") || name == "ruff-project unreadable" || name == "project wins, own config unreadable" { vec![(path.clone(), "bare unreadable reason".into())] } else { vec![] },
                settings_win: if tao { SettingsWin::Tao } else { SettingsWin::Project },
                tao: vec![Silencer { source: SilencerSource::Tao, file: None, setting: "per_file_ignores".into(), glob: Some(glob.into()), selectors: vec!["F401".into()] }],
                tao_checks: vec![], found: Some("/repo/ruff.toml".into()),
                settings: if name == "not read" { vec![] } else { vec![(path.clone(), if unreadable { Err("unreadable".into()) } else { Ok(settings) })] },
                stripped: if project_silencer { vec![(path, Ok(StrippedCopy { path: "/temp/copy.toml".into(), folder: "/temp/not-present".into(), files: &files }))] } else { vec![] },
            };
            let result = merged_cmd(&rule, Path::new("/repo/sub"), &[], &merge, &[], &ports_fakes::FakeFiles::new());
            match expected {
                Err(error) => assert_eq!(result.err().as_deref(), Some(error), "{name}"),
                Ok((cwd, config, rewritten)) => {
                    let (cmd, _) = result.unwrap();
                    let args: Vec<String> = cmd.args.iter().map(|arg| arg.to_string_lossy().into_owned()).collect();
                    assert!(args.contains(&format!("--config={config}")), "{name}: {args:?}");
                    assert_eq!(cmd.cwd.as_deref(), Some(Path::new(cwd)), "{name}");
                    if id == "ruff-project" && project_silencer {
                        assert!(args.contains(&r#"--config=lint.extend-per-file-ignores = {"*" = ["E501"], "sub/tests/*" = ["F401"]}"#.to_string()));
                        return;
                    }
                    assert!(args.contains(&format!("--config=lint.extend-per-file-ignores = {{\"{rewritten}\" = [\"F401\"]}}")), "{name}: {args:?}");
                }
            }
        });
        if case.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
