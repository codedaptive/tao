// codechi:test zut

use super::{run_golangci_lint, GOLANGCI_LINT};
use crate::host::Host;
use crate::types::{Hit, Stop};
use ports::{Cmd, Output, ProcError};
use rules::{RelPath, RuleFile};
use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::path::Path;

const DIR: &str = "/private/tmp/gcl-fix/issues";

fn hit(line: u32, col: u32, what: &str) -> Hit {
    Hit { path: RelPath::new("probe.go"), line: Some(line), col: Some(col), what: what.to_string() }
}

fn os_pair(name: &str, value: &str) -> (OsString, OsString) {
    (OsString::from(name), OsString::from(value))
}

#[test]
fn run_golangci_lint_keeps_go_local_and_reads_the_engines_answer() {
    let rows: [(&str, &str, Result<Output, ProcError>, Result<Vec<Hit>, Stop>); 4] = [
        (
            "findings",
            "staticcheck,govet",
            Ok(Output { code: Some(1), stdout: include_bytes!("fixtures/staticcheck_and_govet.json").to_vec(), stderr: Vec::new() }),
            Ok(vec![
                hit(16, 16, "copylocks: Locked passes lock by value: sync.Mutex"),
                hit(9, 9, "SA1019: strings.Title has been deprecated since Go 1.18 and an alternative has been available since Go 1.0: The rule Title uses for word boundaries does not handle Unicode punctuation properly. Use golang.org/x/text/cases instead."),
                hit(13, 9, "SA4000: identical expressions on the left and right side of the '==' operator"),
            ]),
        ),
        (
            "unknown linter",
            "nosuchlinter",
            Ok(Output { code: Some(3), stdout: Vec::new(), stderr: include_bytes!("fixtures/unknown_linters.stderr").to_vec() }),
            Err(Stop::UnknownCheck {
                said: "Error: unknown linters: 'nosuchlinter', run 'golangci-lint help linters' to see the list of supported linters".to_string(),
            }),
        ),
        (
            "no module",
            "staticcheck",
            Ok(Output {
                code: Some(7),
                stdout: include_bytes!("fixtures/no_module.json").to_vec(),
                stderr: include_bytes!("fixtures/no_module.stderr").to_vec(),
            }),
            Err(Stop::Failed {
                code: Some(7),
                stderr: "level=error msg=\"[linters_context] typechecking error: pattern ./...: directory prefix . does not contain main module or its selected dependencies\"\n".to_string(),
            }),
        ),
        (
            "launch failure",
            "govet",
            Err(ProcError::Spawn { program: "golangci-lint".into(), io: std::io::Error::other("permission denied") }),
            Err(Stop::Failed { code: None, stderr: "golangci-lint: could not run: permission denied".into() }),
        ),
    ];
    for (case, check, answer, want) in rows {
        let text = format!("version = 1\n[[rule]]\nid = \"go-static\"\nengine = \"golangci-lint\"\ncheck = \"{check}\"\nfix = \"f\"\n");
        let file = RuleFile::parse(&text, Path::new(DIR)).unwrap();
        let seen = RefCell::new(None);
        let run = |cmd: &Cmd| {
            *seen.borrow_mut() = Some(cmd.clone());
            answer.as_ref().cloned().map_err(crate::proc_error_copy::proc_error_copy)
        };
        let on_path = |_: &str| -> bool { panic!("golangci-lint's run looks nothing up on PATH") };
        let host = Host {
            ports: crate::fake_ports::fake_ports(), run: &run, on_path: &on_path, raw_chars: &Cell::new(None),
            skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
        };
        let got = run_golangci_lint(&GOLANGCI_LINT, &file.rules[0], Path::new(DIR), &host);
        assert_eq!(got, want, "{case}");
        let cmd = seen.into_inner().unwrap();
        let env = vec![
            os_pair("GOTOOLCHAIN", "local"),
            os_pair("GOPROXY", "off"),
            os_pair("GOSUMDB", "off"),
            os_pair("PWD", "/private/tmp/gcl-fix/issues"),
        ];
        assert_eq!(cmd.env, env, "{case}");
        assert_eq!(cmd.env_remove, vec![OsString::from("GOFLAGS")], "{case}");
    }
}

#[test]
fn unreadable_golangci_lint_config_stops_before_launch() {
    let files = ports_fakes::FakeFiles::new().with_file("/repo/.golangci.yml", b"\xff\xfe");
    let host = Host {
        ports: crate::EnginePorts { files: &files, ..crate::fake_ports::fake_ports() },
        run: &|_| panic!("unreadable config must prevent launch"),
        on_path: &|_| false, raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    for (config, stderr) in [
        (None, if cfg!(windows) {
            r"/repo\.golangci.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
        } else {
            "/repo/.golangci.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
        }),
        (Some(".golangci.yml"), "golangci-lint config `.golangci.yml` cannot be read: not UTF-8 text"),
    ] {
        let mut rule = rules::Rule::new("r", rules::Engine::GolangciLint, "govet");
        rule.config = config.map(String::from);
        assert_eq!(run_golangci_lint(&GOLANGCI_LINT, &rule, Path::new("/repo"), &host),
            Err(Stop::Failed { code: None, stderr: stderr.into() }), "{config:?}");
    }
}

#[test]
fn the_check_run_covers_the_module_or_runs_nothing_with_no_go_package_under_the_paths() {
    let none = Err(Stop::NoFiles { why: rules::NO_FILE_UNDER_PATHS_WHY.to_string() });
    let answer = Output { code: Some(0), stdout: include_bytes!("fixtures/staticcheck_and_govet.json").to_vec(), stderr: Vec::new() };
    let rows: [(&str, &[&str], Option<Result<Vec<Hit>, Stop>>, Option<&str>); 2] = [
        ("no paths: the whole module", &[], None, Some("./...")),
        ("no Go package under the paths: nothing runs", &["one/main.go"], Some(none), None),
    ];
    for (case, only, want, last) in rows {
        let text = "version = 1\n[[rule]]\nid = \"go-static\"\nengine = \"golangci-lint\"\ncheck = \"staticcheck\"\nfix = \"f\"\n";
        let file = RuleFile::parse(text, Path::new(DIR)).unwrap();
        let seen = RefCell::new(None);
        let run = |cmd: &Cmd| {
            *seen.borrow_mut() = Some(cmd.clone());
            Ok(answer.clone())
        };
        let on_path = |_: &str| -> bool { panic!("golangci-lint's run looks nothing up on PATH") };
        let only: Vec<RelPath> = only.iter().map(|path| RelPath::new(path)).collect();
        let host = Host {
            ports: crate::fake_ports::fake_ports(), run: &run, on_path: &on_path, raw_chars: &Cell::new(None),
            skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &only, settings: &[],
        };
        let got = run_golangci_lint(&GOLANGCI_LINT, &file.rules[0], Path::new(DIR), &host);
        if let Some(want) = want {
            assert_eq!(got, want, "{case}");
        }
        let ran = seen.into_inner().map(|cmd| cmd.args.last().unwrap().to_string_lossy().into_owned());
        assert_eq!(ran.as_deref(), last, "{case}");
    }

    let case = "two 17,000-character package names exceed 32,767; neither batch includes ./...";
    let folder = Path::new(crate::fake_top::FAKE_TOP);
    let file = RuleFile::parse("version = 1\n[[rule]]\nid = \"go-static\"\nengine = \"golangci-lint\"\ncheck = \"staticcheck\"\nfix = \"f\"\n", folder).unwrap();
    let names = ["a".repeat(17_000), "b".repeat(17_000)];
    let only = names.each_ref().map(|name| RelPath::new(&format!("{name}/main.go")));
    let files = ports_fakes::FakeFiles::new()
        .with_file(folder.join(only[0].as_str()), b"")
        .with_file(folder.join(only[1].as_str()), b"");
    let ports = crate::EnginePorts { files: &files, ..crate::fake_ports::fake_ports() };
    let seen = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        let packages: Vec<_> = cmd.args.iter().filter(|arg| arg.to_string_lossy().starts_with("./")).cloned().collect();
        let index = seen.borrow().len();
        seen.borrow_mut().push(packages);
        let report = serde_json::json!({"Issues": [{"FromLinter": "staticcheck", "Text": (["first", "second"][index]),
            "Pos": {"Filename": only[index].as_str(), "Line": 3, "Column": 1}}]});
        Ok(Output { code: Some(1), stdout: report.to_string().into_bytes(), stderr: vec![] })
    };
    let host = Host {
        ports, run: &run, on_path: &|_| false, raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &only, settings: &[],
    };
    assert_eq!(run_golangci_lint(&GOLANGCI_LINT, &file.rules[0], folder, &host), Ok(vec![
        Hit { path: only[0].clone(), line: Some(3), col: Some(1), what: "first".into() },
        Hit { path: only[1].clone(), line: Some(3), col: Some(1), what: "second".into() },
    ]), "{case}");
    assert_eq!(*seen.borrow(), names.map(|name| vec![OsString::from(format!("./{name}"))]), "{case}");

    let case = "15 quoted program + 321 fixed arguments + 18 spaces + 2 × (1 space + 2 for ./ + 16,203) + 1 NUL = 32,767: one batch";
    let names = ["a".repeat(16_203), "b".repeat(16_203)];
    let only = names.each_ref().map(|name| RelPath::new(&format!("{name}/main.go")));
    let files = ports_fakes::FakeFiles::new()
        .with_file(folder.join(only[0].as_str()), b"")
        .with_file(folder.join(only[1].as_str()), b"");
    let seen = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        seen.borrow_mut().push(cmd.args[18..].to_vec());
        Ok(Output { code: Some(0), stdout: br#"{"Issues":[]}"#.to_vec(), stderr: vec![] })
    };
    let ports = crate::EnginePorts { files: &files, ..crate::fake_ports::fake_ports() };
    let host = Host { ports, run: &run, only: &only, ..host };
    assert_eq!(run_golangci_lint(&GOLANGCI_LINT, &file.rules[0], folder, &host), Ok(vec![]), "{case}");
    assert_eq!(seen.into_inner(), [names.map(|name| OsString::from(format!("./{name}")))], "{case}");
}

#[test]
fn run_golangci_lint_explicit_config_nested_unreadable() {
    let files = ports_fakes::FakeFiles::new().with_file("/repo/a/b/own.yml", b"\xff\xfe");
    let ports = crate::EnginePorts { files: &files, ..crate::fake_ports::fake_ports() };
    let mut rule = rules::Rule::new("r", rules::Engine::GolangciLint, "govet");
    rule.config = Some("a/b/own.yml".into());
    let expected = if cfg!(windows) {
        r"golangci-lint config `a\b\own.yml` cannot be read: not UTF-8 text"
    } else {
        "golangci-lint config `a/b/own.yml` cannot be read: not UTF-8 text"
    };
    crate::check_host::check_host(ports, None, |host| {
        assert_eq!(run_golangci_lint(&GOLANGCI_LINT, &rule, Path::new("/repo"), host),
            Err(Stop::Failed { code: None, stderr: expected.into() }));
    });
}
