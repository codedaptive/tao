// codechi:test zit
use super::home::Home;
use crate::app::ProcessValues;
use ports_fakes::FakeClock;
use std::{fs, io};

#[test]
fn check_body() {
    for (name, text, inside, relative, message) in [
        ("trusted", "[refusal_overrides]\nrecords_through_links = true\n", false, false, ""),
        ("inside", "[refusal_overrides]\nrecords_through_links = true\n", true, false, "untrusted"),
        ("bad key", "[refusal_overrides]\nnope = true\n", false, false, "nope: not a setting of the user's config"),
        ("bad value", "[refusal_overrides]\nrecords_through_links = 1\n", false, false, "records_through_links: must be true"),
        ("false", "[refusal_overrides]\nrecords_through_links = false\n", false, false, ""),
        ("relative home", "[refusal_overrides]\nrecords_through_links = true\n", true, true, "relative"),
        ("no table inside", "state = false\n", true, false, ""),
    ] {
        let home = Home::new();
        let repo = Home::new();
        let cwd = if inside { &home.0 } else { &repo.0 };
        let config = home.0.join(".config").join("cctao").join("config.toml");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(&config, text).unwrap();
        let rules = cwd.join("tao.toml");
        fs::write(&rules, "version = 1\n").unwrap();
        let clock = FakeClock::new(0);
        let process = ProcessValues {
            home: if relative { crate::Home::NotAbsolute("relative-home".into()) } else { crate::Home::Absolute(home.0.clone()) },
            vars: engines::EnvVars(vec![("PATH".into(), std::env::var_os("PATH").unwrap_or_default())]),
            exe: Err(io::Error::other("no exe")), interactive: false, clock: &clock,
        };
        let args = vec!["check".to_string(), "--rules".to_string(), rules.to_string_lossy().into_owned()];
        let (mut out, mut err) = (Vec::new(), Vec::new());
        crate::run(&args, cwd, process, &mut out, &mut err);
        let err = String::from_utf8(err).unwrap();
        let expected = match message {
            "" => String::new(),
            "untrusted" => format!("cctao: overrides in {} not applied: it lies inside the repository being checked, {}\n", config.display(), cwd.canonicalize().unwrap().display()),
            "relative" => format!("cctao: {} is not absolute (relative-home), so nothing is kept for this run\n", engines::HOME_VAR),
            other => format!("cctao: {}: [refusal_overrides] {other}\n", config.display()),
        };
        let lines: String = err.lines().filter(|line| line.contains("overrides") || line.contains("nothing is kept for this run")).map(|line| format!("{line}\n")).collect();
        assert_eq!(lines, expected, "{name}: {err}");
    }
}

#[test]
fn check_reports_user_overrides_in_force() {
    for (name, text, inside, home_kind, applied) in [
        ("trusted", Some("[refusal_overrides]\nrecords_through_links = true\nconfig_through_link = true\n"), false, "absolute", "both"),
        ("records only", Some("[refusal_overrides]\nrecords_through_links = true\n"), false, "absolute", "records"),
        ("config only", Some("[refusal_overrides]\nconfig_through_link = true\n"), false, "absolute", "config"),
        ("inside repository", Some("[refusal_overrides]\nrecords_through_links = true\nconfig_through_link = true\n"), true, "absolute", "none"),
        ("relative home", Some("[refusal_overrides]\nrecords_through_links = true\nconfig_through_link = true\n"), false, "relative", "none"),
        ("false", Some("[refusal_overrides]\nrecords_through_links = false\n"), false, "absolute", "none"),
        ("no config", None, false, "absolute", "none"),
        ("no home", Some("[refusal_overrides]\nrecords_through_links = true\n"), false, "unset", "none"),
    ] {
        for json_output in [false, true] {
            let home = Home::new();
            let repo = Home::new();
            let cwd = if inside { &home.0 } else { &repo.0 };
            let config = home.0.join(".config").join("cctao").join("config.toml");
            if let Some(text) = text {
                fs::create_dir_all(config.parent().unwrap()).unwrap();
                fs::write(&config, text).unwrap();
            }
            let rules = cwd.join("tao.toml");
            fs::write(&rules, "version = 1\n").unwrap();
            let clock = FakeClock::new(0);
            let process = ProcessValues {
                home: match home_kind {
                    "relative" => crate::Home::NotAbsolute("relative-home".into()),
                    "unset" => crate::Home::Unset,
                    _ => crate::Home::Absolute(home.0.clone()),
                },
                vars: engines::EnvVars(vec![("PATH".into(), std::env::var_os("PATH").unwrap_or_default())]),
                exe: Err(io::Error::other("no exe")), interactive: false, clock: &clock,
            };
            let mut args = vec!["check".to_string(), "--rules".to_string(), rules.to_string_lossy().into_owned()];
            if json_output {
                args.push("--json".to_string());
            }
            let (mut out, mut err) = (Vec::new(), Vec::new());
            crate::run(&args, cwd, process, &mut out, &mut err);
            let out = String::from_utf8(out).unwrap();
            if json_output {
                let value: serde_json::Value = serde_json::from_str(&out).unwrap();
                let expected = match applied {
                    "both" => serde_json::json!([
                        {"setting": "config_through_link", "file": config.display().to_string()},
                        {"setting": "records_through_links", "file": config.display().to_string()}
                    ]),
                    "config" => serde_json::json!([
                        {"setting": "config_through_link", "file": config.display().to_string()}
                    ]),
                    "records" => serde_json::json!([
                        {"setting": "records_through_links", "file": config.display().to_string()}
                    ]),
                    _ => serde_json::json!([]),
                };
                assert_eq!(value["overrides_in_force"], expected, "{name}: {out}");
            } else {
                let lines: Vec<&str> = out.lines().filter(|line| line.starts_with("override in force:")).collect();
                let expected = match applied {
                    "both" => vec![
                        format!("override in force: config_through_link ({})", config.display()),
                        format!("override in force: records_through_links ({})", config.display()),
                    ],
                    "config" => vec![format!("override in force: config_through_link ({})", config.display())],
                    "records" => vec![format!("override in force: records_through_links ({})", config.display())],
                    _ => vec![],
                };
                assert_eq!(lines, expected, "{name}: {out}");
            }
        }
    }
}

#[test]
fn check_body_rejects_config_inside_git_top_or_rule_folder() {
    for (name, git_top) in [("git top above current folder", true), ("rule folder outside current folder", false)] {
        let root = Home::new();
        let current = Home::new();
        let (cwd, home, rule_folder, forbidden) = if git_top {
            let cwd = root.0.join("subfolder");
            fs::create_dir(&cwd).unwrap();
            let mut cmd = procio::Cmd::new("git");
            cmd.cwd = Some(root.0.clone());
            cmd.env_remove = std::env::vars_os().map(|(key, _)| key).collect();
            cmd.env = vec![
                ("PATH".into(), std::env::var_os("PATH").unwrap_or_default()),
                ("HOME".into(), root.0.clone().into_os_string()),
                ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
            ];
            cmd.args = ["init", "-q"].iter().map(|arg| (*arg).into()).collect();
            let output = procio::run(&cmd, &host::SystemClock::new()).unwrap();
            assert_eq!(output.code, Some(0), "{name}: {}", String::from_utf8_lossy(&output.stderr));
            (cwd.clone(), root.0.clone(), cwd, root.0.clone())
        } else {
            let rules = root.0.join("rules");
            let home = rules.join("home");
            fs::create_dir_all(&home).unwrap();
            (current.0.clone(), home, rules.clone(), rules)
        };
        let config = home.join(".config").join("cctao").join("config.toml");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(&config, "[refusal_overrides]\nrecords_through_links = true\n").unwrap();
        let rules = rule_folder.join("tao.toml");
        fs::write(&rules, "version = 1\n").unwrap();
        let clock = FakeClock::new(0);
        let process = ProcessValues {
            home: crate::Home::Absolute(home),
            vars: engines::EnvVars(vec![("PATH".into(), std::env::var_os("PATH").unwrap_or_default())]),
            exe: Err(io::Error::other("no exe")), interactive: false, clock: &clock,
        };
        let args = vec!["check".to_string(), "--rules".to_string(), rules.to_string_lossy().into_owned()];
        let (mut out, mut err) = (Vec::new(), Vec::new());
        crate::run(&args, &cwd, process, &mut out, &mut err);
        let err = String::from_utf8(err).unwrap();
        let expected = format!("cctao: overrides in {} not applied: it lies inside the repository being checked, {}", config.display(), forbidden.canonicalize().unwrap().display());
        assert!(err.lines().any(|line| line == expected), "{name}: {err}");
    }
}
