// codechi:test zut

use super::entry_cmd_tests::fake_entry;
use super::{run_plain, Entry, Narrow, ParamArg, Params, Pick, Reach, Threshold};
use crate::host::Host;
use crate::types::{Hit, ParseError, Stop};
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use procio::{Cmd, Output, ProcError};
use rules::{RelPath, Rule, RuleFile};
use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

const FOLDER: &str = "/no/such/engines-zut-folder";
static ALLOW: [ParamArg; 1] = [ParamArg { name: "allow", flag: "--allow=" }];

/// The fake entry with an `allow` param and a config option; it says the check is unknown when stderr holds
/// "unknown check <check>", and reads stdout `hit` as one hit whose message names the check and the cwd.
fn lint() -> Entry {
    Entry {
        unknown: |out, check| {
            let stderr = String::from_utf8_lossy(&out.stderr);
            stderr.contains(&format!("unknown check {check}")).then(|| stderr.trim().to_string())
        },
        read: |out, check, cwd, _| match out.stdout.as_slice() {
            b"hit" => Ok(vec![Hit {
                path: RelPath::new("a.py"),
                line: Some(3),
                col: None,
                what: format!("{check} in {}", cwd.display()),
            }]),
            _ => Err(ParseError { why: "not lint output".to_string() }),
        },
        ..fake_entry(Pick::Arg("--select="), Params::Args(&ALLOW), Some("--config="))
    }
}

fn rule(check: &str, extra: &str) -> Rule {
    let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"ruff\"\ncheck = \"{check}\"\nfix = \"f\"\n{extra}");
    RuleFile::parse(&text, Path::new(FOLDER)).unwrap().rules.remove(0)
}

fn run(entry: &Entry, rule: &Rule, answer: Output) -> (Result<Vec<Hit>, Stop>, Vec<Cmd>, Option<usize>) {
    let ran = RefCell::new(Vec::new());
    let host_run = |cmd: &Cmd| -> Result<Output, ProcError> {
        ran.borrow_mut().push(cmd.clone());
        Ok(answer.clone())
    };
    let raw_chars = Cell::new(None);
    let got = run_plain(entry, rule, Path::new(FOLDER), &Host {
        ports: crate::fake_ports::fake_ports(), run: &host_run, on_path: &|_| true, raw_chars: &raw_chars,
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    });
    (got, ran.into_inner(), raw_chars.get())
}

fn answer(code: i32, stdout: &str, stderr: &str) -> Output {
    Output { code: Some(code), stdout: stdout.as_bytes().to_vec(), stderr: stderr.as_bytes().to_vec() }
}

fn failed(stderr: &str) -> Result<Vec<Hit>, Stop> {
    Err(Stop::Failed { code: None, stderr: stderr.to_string() })
}

#[test]
fn params_the_entry_cannot_use_fail_with_the_param_why_and_nothing_runs() {
    let (got, ran, _) = run(&lint(), &rule("E711", "params = { allow = \"E1\" }\n"), answer(0, "hit", ""));
    assert_eq!(got, failed("lint param allow: must be a list of strings"));
    assert!(ran.is_empty(), "{ran:?}");
    let (got, ran, _) = run(&lint(), &rule("E711", "params = { deny = [\"E1\"] }\n"), answer(0, "hit", ""));
    assert_eq!(got, failed("lint param deny: a lint rule reads only the `allow` param"));
    assert!(ran.is_empty(), "{ran:?}");
}

#[test]
fn a_check_file_entry_has_no_standard_run_and_nothing_runs() {
    let entry = Entry { pick: Pick::File("--rule"), params: Params::Template, ..lint() };
    let (got, ran, _) = run(&entry, &rule("rules/x.yml", ""), answer(0, "hit", ""));
    assert_eq!(got, failed("lint has no standard run for a check file"));
    assert!(ran.is_empty(), "{ran:?}");
}

#[test]
fn the_check_params_and_config_reach_the_command_and_the_run_is_counted_and_read() {
    for (name, entry, extra, args) in [
        (
            "command and answer", lint(), "config = \"lint.toml\"\nparams = { allow = [\"E1\", \"E2\"] }\n",
            &["check", "--select=E711", "--allow=E1", "--allow=E2", "--config=lint.toml", "."][..],
        ),
        ("answer only", Entry { pick: Pick::None, ..lint() }, "", &["check", "."]),
    ] {
        let (got, ran, raw_chars) = run(&entry, &rule("E711", extra), answer(0, "hit", ""));
        assert_eq!(ran.len(), 1, "{name}");
        assert_eq!(ran[0].program, OsString::from("lint"), "{name}");
        assert_eq!(ran[0].args, args.iter().map(OsString::from).collect::<Vec<_>>(), "{name}");
        assert_eq!(ran[0].cwd, Some(PathBuf::from(FOLDER)), "{name}");
        assert_eq!(raw_chars, Some(3), "{name}");
        let hit = Hit { path: RelPath::new("a.py"), line: Some(3), col: None, what: format!("E711 in {FOLDER}") };
        assert_eq!(got, Ok(vec![hit]), "{name}");
    }
}

#[test]
fn an_unknown_check_stops_with_the_engines_words_after_a_counted_run() {
    let (got, ran, raw_chars) = run(&lint(), &rule("ZZZ999", ""), answer(2, "", "unknown check ZZZ999\n"));
    assert_eq!(got, Err(Stop::UnknownCheck { said: "unknown check ZZZ999".to_string() }));
    assert_eq!(ran.len(), 1);
    assert_eq!(raw_chars, Some(21));
}

#[test]
fn words_about_another_check_are_left_to_the_reader() {
    let (got, _, _) = run(&lint(), &rule("E711", ""), answer(2, "", "unknown check ZZZ999\n"));
    assert_eq!(got, Err(Stop::Failed { code: Some(2), stderr: "unknown check ZZZ999\n".to_string() }));
}

#[test]
fn output_the_reader_cannot_read_fails_with_the_exit_code() {
    let (got, _, _) = run(&lint(), &rule("E711", ""), answer(2, "garbage", ""));
    assert_eq!(got, Err(Stop::Failed { code: Some(2), stderr: "not lint output".to_string() }));
    let (got, _, _) = run(&lint(), &rule("E711", ""), answer(2, "garbage", "lint: bad flag"));
    assert_eq!(got, Err(Stop::Failed { code: Some(2), stderr: "lint: bad flag".to_string() }));
}

static COMPLEXITY: [Threshold; 1] = [Threshold {
    name: "max_complexity",
    check: "C901",
    max: 50,
    setting: |n| format!("lint.mccabe.max-complexity={n}"),
}];

/// `lint()` with the `allow` param and a `max_complexity` threshold passed as a `--config=` argument.
fn limited() -> Entry {
    let params = Params::Thresholds { args: &ALLOW, thresholds: &COMPLEXITY, reach: Reach::Arg("--config=") };
    Entry { params, ..lint() }
}

#[test]
fn a_threshold_follows_the_params_and_the_rules_config_in_one_run() {
    let rule = rule("C901", "config = \"lint.toml\"\nparams = { allow = [\"E1\"], max_complexity = 12 }\n");
    let (got, ran, raw_chars) = run(&limited(), &rule, answer(0, "hit", ""));
    let args =
        ["check", "--select=C901", "--allow=E1", "--config=lint.toml", "--config=lint.mccabe.max-complexity=12", "."];
    assert_eq!(ran.len(), 1);
    assert_eq!(ran[0].args, args.map(OsString::from).to_vec());
    assert!(ran[0].env.is_empty(), "{:?}", ran[0].env);
    assert_eq!(raw_chars, Some(3));
    let hit = Hit { path: RelPath::new("a.py"), line: Some(3), col: None, what: format!("C901 in {FOLDER}") };
    assert_eq!(got, Ok(vec![hit]));
}

#[test]
fn threshold_setup_errors_fail_before_launch() {
    let reach = Reach::File { option: "--config=", ext: "toml", own: None };
    let file = Entry { params: Params::Thresholds { args: &ALLOW, thresholds: &COMPLEXITY, reach }, ..lint() };
    for (name, entry, limit, why) in [
        ("out of range", limited(), 0, "lint param max_complexity: must be a whole number from 1 to 50"),
        ("threshold file write fails", file, 12, "cannot write the lint threshold config: outside the folder"),
    ] {
        let files = FakeFiles::new().with_failing_call(FilesOp::MakeTempFile, 1, FileError::Outside);
        let host = Host {
            ports: crate::EnginePorts { files: &files, ..crate::fake_ports::fake_ports() },
            run: &|_| panic!("{name}: unexpected launch"),
            on_path: &|_| true,
            raw_chars: &Cell::new(None),
            skipped: &Default::default(),
            uncertain: &Default::default(),
            base: None,
            only: &[],
            settings: &[],
        };
        let rule = rule("C901", &format!("params = {{ max_complexity = {limit} }}\n"));
        assert_eq!(run_plain(&entry, &rule, Path::new(FOLDER), &host), failed(why), "{name}");
    }
}

#[test]
fn a_param_in_neither_list_fails_naming_the_args_and_the_thresholds() {
    let (got, ran, _) = run(&limited(), &rule("C901", "params = { deny = [\"E1\"] }\n"), answer(0, "hit", ""));
    assert_eq!(got, failed("lint param deny: a lint rule reads only the `allow`, `max_complexity` param"));
    assert!(ran.is_empty(), "{ran:?}");
}

#[test]
fn a_thresholds_entry_with_no_threshold_given_runs_as_args_with_the_rules_config() {
    let rule = rule("C901", "config = \"lint.toml\"\nparams = { allow = [\"E1\"] }\n");
    let (_, ran, _) = run(&limited(), &rule, answer(0, "hit", ""));
    let args = ["check", "--select=C901", "--allow=E1", "--config=lint.toml", "."];
    assert_eq!(ran[0].args, args.map(OsString::from).to_vec());
}

#[test]
fn the_check_run_is_narrowed_to_the_hosts_only() {
    let paths = Entry {
        engine: rules::Engine::Ruff,
        narrow: Narrow::Paths { whole: &["."], flags: &["--force-exclude"] },
        ..lint()
    };
    let only = [RelPath::new("src/a.py")];
    let cases: [(&str, &Entry, &[RelPath], &[&str]); 3] = [
        ("narrowed to the file's folder", &paths, &only, &["check", "--select=E711", "--force-exclude", "./src"]),
        ("no only", &paths, &[], &["check", "--select=E711", "."]),
        ("cannot narrow", &lint(), &only, &["check", "--select=E711", "."]),
    ];
    for (label, entry, only, args) in cases {
        let ran = RefCell::new(Vec::new());
        let host_run = |cmd: &Cmd| -> Result<Output, ProcError> {
            ran.borrow_mut().push(cmd.args.clone());
            Ok(answer(0, "hit", ""))
        };
        let host = Host {
            ports: crate::fake_ports::fake_ports(), run: &host_run, on_path: &|_| true, raw_chars: &Cell::new(None),
            skipped: &Default::default(), uncertain: &Default::default(), base: None, only, settings: &[],
        };
        let got = run_plain(entry, &rule("E711", ""), Path::new(FOLDER), &host);
        assert!(got.is_ok(), "{label}: {got:?}");
        assert_eq!(ran.into_inner(), vec![args.iter().map(OsString::from).collect::<Vec<_>>()], "{label}");
    }
}

#[test]
fn a_missing_program_stops_before_counting_or_reading() {
    let chars = Cell::new(None);
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &|cmd| Err(ProcError::NotFound { program: cmd.program.clone() }),
        on_path: &|_| true,
        raw_chars: &chars,
        skipped: &Default::default(),
        uncertain: &Default::default(),
        base: None,
        only: &[],
        settings: &[],
    };
    let result = run_plain(&lint(), &rule("E711", ""), Path::new(FOLDER), &host);
    assert_eq!(result, Err(Stop::NotOnPath { program: "lint".into() }));
    assert_eq!(chars.get(), None);
}
