// codechi:test zit
use super::home::Home;
use crate::app::ProcessValues;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

const WARNING: &str = "cctao: warning: CCTAO_JOBS must be a positive integer; using engine defaults";

fn executable(folder: &Path, name: &str, version: &str, output: &str) {
    let path = folder.join(name);
    let log = folder.join(format!("{name}.log"));
    let quoted = log.to_string_lossy().replace('\'', "'\\''");
    let script = format!(
        "#!/bin/sh\ncase \" $* \" in *' --version '*) printf '%s\\n' '{version}'; exit 0;; *' --help '*) if [ \"{name} $*\" = 'ast-grep scan --custom-languages ignore --help' ]; then printf '%s\\n' '--threads N'; fi; exit 0;; esac\nprintf '%s\\t' \"$@\" >> '{quoted}'\nprintf '\\n' >> '{quoted}'\nprintf '%s' '{output}'\n"
    );
    fs::write(&path, script).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn fixture() -> (Home, Home) {
    let repo = Home::new();
    let tools = Home::new();
    executable(&tools.0, "rg", "ripgrep 15.2.0", "");
    executable(&tools.0, "ruff", "ruff 0.17.0", "[]");
    executable(&tools.0, "ast-grep", "ast-grep 0.51.0", "");
    fs::write(repo.0.join("sample.py"), "print('hello')\n").unwrap();
    fs::write(repo.0.join("tao.toml"), concat!(
        "version = 1\n",
        "[[rule]]\nid = 'first'\nengine = 'ripgrep'\ncheck = 'first'\npaths = ['**/*.py']\nfix = 'Fix it.'\n",
        "[[rule]]\nid = 'second'\nengine = 'ripgrep'\ncheck = 'second'\npaths = ['**/*.py']\nfix = 'Fix it.'\n",
        "[[rule]]\nid = 'python'\nengine = 'ruff'\ncheck = 'F401'\npaths = ['**/*.py']\nfix = 'Fix it.'\n",
    )).unwrap();
    for args in [&["init", "-q"][..], &["add", "."][..], &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "fixture"][..]] {
        let output = Command::new("/usr/bin/git").args(args).current_dir(&repo.0)
            .env_clear().env("PATH", "/usr/bin:/bin").env("HOME", &tools.0)
            .env("GIT_CONFIG_NOSYSTEM", "1").output().unwrap();
        assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    }
    (repo, tools)
}

fn invoke(repo: &Path, tools: &Path, args: &[&str], jobs: Option<OsString>) -> (u8, String, String) {
    let clock = ports_fakes::FakeClock::new(0);
    let mut vars = vec![("PATH".into(), format!("{}:/usr/bin:/bin", tools.display()).into())];
    if let Some(value) = jobs { vars.push(("CCTAO_JOBS".into(), value)); }
    let process = ProcessValues {
        home: crate::Home::Unset,
        vars: engines::EnvVars(vars),
        exe: Err(io::Error::other("no executable")),
        interactive: false,
        clock: &clock,
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = crate::run(&args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>(), repo, process, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

fn worker_lines(stderr: &str) -> Vec<&str> {
    stderr.lines().filter(|line| line.starts_with("cctao: workers:")).collect()
}

fn launch_count(tools: &Path, engine: &str) -> usize {
    fs::read_to_string(tools.join(format!("{engine}.log"))).unwrap_or_default().lines().count()
}

fn assert_threads(tools: &Path, engine: &str, previous: usize, valid: bool) {
    let log = fs::read_to_string(tools.join(format!("{engine}.log"))).unwrap();
    for line in log.lines().skip(previous) {
        let args: Vec<_> = line.split('\t').collect();
        let flags: Vec<_> = args.iter().enumerate()
            .filter(|(_, arg)| **arg == "--threads" || arg.starts_with("--threads="))
            .map(|(at, _)| at).collect();
        if valid {
            assert_eq!(flags.len(), 1, "{engine}: {args:?}");
            let at = flags[0];
            assert_eq!(args[at], "--threads", "{engine}: {args:?}");
            assert_eq!(args.get(at + 1), Some(&"2"), "{engine}: {args:?}");
            assert!(args.iter().position(|arg| *arg == "--").is_none_or(|end| at + 1 < end), "{engine}: {args:?}");
        } else {
            assert!(flags.is_empty(), "{engine}: {args:?}");
        }
    }
}

#[test]
fn worker_diagnostics_leave_command_results_unchanged() {
    let (repo, tools) = fixture();
    for (command, json, base, expected_exit, engine) in [
        ("check", false, false, 0, "rg"),
        ("check", true, false, 0, "rg"),
        ("check", false, true, 0, "rg"),
        ("check", true, true, 0, "rg"),
        ("baseline", false, false, 1, "ast-grep"),
        ("baseline", true, false, 1, "ast-grep"),
    ] {
        let mut args = if command == "check" {
            vec!["check"]
        } else {
            vec!["baseline", "test", "--set", "comments@1"]
        };
        if json { args.push("--json"); }
        if base { args.extend(["--base", "HEAD"]); }
        let previous = launch_count(&tools.0, engine);
        let previous_ruff = launch_count(&tools.0, "ruff");
        let (base_code, base_out, base_err) = invoke(&repo.0, &tools.0, &args, None);
        assert_eq!(base_code, expected_exit, "{args:?}: {base_out}\n{base_err}");
        assert!(worker_lines(&base_err).is_empty(), "{args:?}: {base_err}");
        assert!(!base_err.contains("CCTAO_JOBS"), "{args:?}: {base_err}");
        assert!(launch_count(&tools.0, engine) >= previous + 2, "{args:?}: {base_err}");
        assert_threads(&tools.0, engine, previous, false);
        if command == "check" { assert!(launch_count(&tools.0, "ruff") > previous_ruff, "{args:?}: {base_err}"); }
        for (name, value, valid) in [
            ("valid", OsString::from("0002"), true),
            ("invalid", OsString::from("secret-invalid-value"), false),
            ("non-unicode", OsString::from_vec(vec![0xff]), false),
        ] {
            let previous = launch_count(&tools.0, engine);
            let (code, out, err) = invoke(&repo.0, &tools.0, &args, Some(value));
            assert!(launch_count(&tools.0, engine) >= previous + 2, "{args:?} {name}: {err}");
            assert_threads(&tools.0, engine, previous, valid);
            assert_eq!(code, base_code, "{args:?} {name}: {err}");
            if json {
                assert_eq!(serde_json::from_str::<serde_json::Value>(&out).unwrap(), serde_json::from_str::<serde_json::Value>(&base_out).unwrap(), "{args:?} {name}");
            } else {
                assert_eq!(out, base_out, "{args:?} {name}");
            }
            let workers = worker_lines(&err);
            let warnings: Vec<_> = err.lines().filter(|line| line.contains("CCTAO_JOBS")).collect();
            if !valid {
                assert_eq!(warnings, vec![WARNING], "{args:?} {name}: {err}");
                assert!(workers.is_empty(), "{args:?} {name}: {err}");
                assert!(!err.contains("secret-invalid-value"), "{err}");
                continue;
            }
            assert!(warnings.is_empty(), "{args:?}: {err}");
            let (unbounded, prefix) = if command == "check" {
                assert_eq!(workers.len(), 2, "{err}");
                assert_eq!(workers.iter().filter(|line| **line == "cctao: workers: ripgrep limit=2").count(), 1, "{err}");
                ("ruff", "cctao: workers: ruff unbounded (")
            } else {
                assert_eq!(workers.len(), 1, "{err}");
                ("ast-grep", "cctao: workers: ast-grep unbounded (")
            };
            let reasons: Vec<_> = workers.iter().filter_map(|line| line.strip_prefix(prefix).and_then(|s| s.strip_suffix(')'))).collect();
            assert_eq!(reasons.len(), 1, "{err}");
            let reason = reasons[0].trim();
            assert!(!reason.is_empty(), "{err}");
            if unbounded == "ast-grep" {
                assert!(reason.split(|c: char| !c.is_ascii_digit()).any(|token| token == "2"), "{err}");
            }
        }
    }
}
