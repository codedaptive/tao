// codechi:test zut

use super::{run_eslint_with, ESLINT};
use crate::host::Host;
use crate::types::{Hit, Stop};
use procio::{Cmd, Output};
use rules::{RelPath, RuleFile};
use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::path::Path;

const NV: &str = "/private/tmp/tm-eslint-fixtures/nv";
const FAT: &str = "/private/tmp/tm-eslint-fixtures/fat";
const EMPTY_CONFIG_WARNING: &str = "(node:898) ESLintEmptyConfigWarning: Running ESLint with an empty config (from /private/tmp/tm-eslint-fixtures/fat/eslint.config.mjs). Please double-check that this is what you want. If you want to run ESLint with an empty config, export [{}] to remove this warning.\n(Use `node --trace-warnings ...` to show where the warning was created)\n";
const NO_FILE: &str = "ESLint linted no file in the rule's paths that git lists (its config decides which files it lints)";

struct Row {
    name: &'static str,
    check: &'static str,
    params: &'static str,
    folder: &'static str,
    answer: Result<(i32, &'static [u8], &'static [u8]), &'static str>,
    listing: Result<Option<&'static [&'static str]>, ()>,
    only: &'static [&'static str],
    want: Result<Vec<Hit>, Stop>,
    args: Option<&'static [&'static str]>,
    counted: bool,
}

fn no_var_hit() -> Hit {
    Hit { path: RelPath::new("example.js"), line: Some(1), col: Some(1), what: "Unexpected var, use let or const instead.".into() }
}

const FIXED: [&str; 6] =
    ["--format", "json", "--no-inline-config", "--no-ignore", "--pass-on-unpruned-suppressions", "--no-error-on-unmatched-pattern"];
const NO_VAR_ARGS: &[&str] = &[FIXED[0], FIXED[1], FIXED[2], FIXED[3], FIXED[4], FIXED[5], "--rule", "{\"no-var\":\"error\"}", "."];

fn run_row(row: &Row) -> (Result<Vec<Hit>, Stop>, Vec<Vec<OsString>>, Option<usize>) {
    let text = format!(
        "version = 1\n[[rule]]\nid = \"e\"\nengine = \"eslint\"\ncheck = \"{}\"\nfix = \"f\"\n{}",
        row.check, row.params
    );
    let folder = Path::new(row.folder);
    let file = RuleFile::parse(&text, folder).unwrap();
    let seen = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        seen.borrow_mut().push(cmd.args.clone());
        let (code, stdout, stderr) = row.answer.map_err(|program| ports::ProcError::NotFound { program: program.into() })?;
        Ok(Output { code: Some(code), stdout: stdout.to_vec(), stderr: stderr.to_vec() })
    };
    let on_path = |_: &str| -> bool { panic!("run_eslint_with looks nothing up on PATH") };
    let raw_chars = Cell::new(None);
    let only: Vec<RelPath> = row.only.iter().map(|path| RelPath::new(path)).collect();
    let host = Host {
        ports: crate::fake_ports::fake_ports(), run: &run, on_path: &on_path, raw_chars: &raw_chars,
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &only, settings: &[],
    };
    let listed = |at: &Path| {
        assert_eq!(at, folder);
        row.listing
            .map(|listing| listing.map(|files| files.iter().map(|file| RelPath::new(file)).collect()))
            .map_err(|()| Stop::Failed { code: Some(128), stderr: "fatal: index file corrupt".into() })
    };
    let got = run_eslint_with(&listed, &ESLINT, &file.rules[0], folder, &host);
    (got, seen.into_inner(), raw_chars.get())
}

#[test]
fn worker_probe_output_cannot_supply_eslint_checked_files() {
    let reports = std::sync::Mutex::default();
    let ports = crate::EnginePorts { jobs: Some(3), worker_runs: Some(&reports), ..crate::fake_ports::fake_ports() };
    let run = |cmd: &Cmd| {
        let stdout = if cmd.args.iter().any(|arg| arg == "--help") {
            include_bytes!("fixtures/no_var_and_unused.json").to_vec()
        } else {
            include_bytes!("fixtures/no_files.json").to_vec()
        };
        Ok(Output { code: Some(0), stdout, stderr: vec![] })
    };
    let rule = rules::Rule::new("e", rules::Engine::Eslint, "no-var");
    crate::check_host::check_host(ports, None, |host| {
        let host = Host { run: &run, ..*host };
        let result = run_eslint_with(&|_| Ok(None), &ESLINT, &rule, Path::new(NV), &host);
        assert!(matches!(result, Err(Stop::NoFiles { .. })));
    });
    assert!(matches!(reports.into_inner().unwrap().as_slice(), [(rules::Engine::Eslint, crate::WorkerBound::Unbounded(_))]));
}

#[test]
fn run_eslint_with_settles_hits_listing_and_stops() {
    let two_rules: &[u8] = include_bytes!("fixtures/no_var_and_unused.json");
    let no_file = || Err(Stop::NoFiles { why: NO_FILE.into() });
    let rows = [
        Row { name: "launch failed with empty listing", check: "no-var", params: "", folder: NV, answer: Err("eslint"),
              listing: Ok(Some(&[])), only: &[], want: Err(Stop::NotOnPath { program: "eslint".into() }),
              args: Some(NO_VAR_ARGS), counted: false },
        Row { name: "listing failed", check: "no-var", params: "", folder: NV, answer: Ok((1, two_rules, b"")), listing: Err(()), only: &[],
              want: Err(Stop::Failed { code: Some(128), stderr: "fatal: index file corrupt".into() }), args: None, counted: false },
        Row { name: "the --rule pair before .", check: "no-var", params: "", folder: NV, answer: Ok((1, two_rules, b"")), listing: Ok(None), only: &[], want: Ok(vec![no_var_hit()]), args: Some(NO_VAR_ARGS), counted: true },
        Row { name: "paths given: the --rule pair before them", check: "no-var", params: "", folder: NV, answer: Ok((1, two_rules, b"")), listing: Ok(None), only: &["example.js", "src/a.js"],
              want: Ok(vec![no_var_hit()]), args: Some(&[FIXED[0], FIXED[1], FIXED[2], FIXED[3], FIXED[4], FIXED[5], "--rule", "{\"no-var\":\"error\"}", "./example.js", "./src/a.js"]), counted: true },
        Row { name: "paths given and a config: the --rule pair after the config, before the paths", check: "no-var", params: "config = \"lint.mjs\"\n", folder: NV, answer: Ok((1, two_rules, b"")),
              listing: Ok(None), only: &["example.js"], want: Ok(vec![no_var_hit()]),
              args: Some(&[FIXED[0], FIXED[1], FIXED[2], FIXED[3], FIXED[4], FIXED[5], "--config=lint.mjs", "--rule", "{\"no-var\":\"error\"}", "./example.js"]), counted: true },
        Row { name: "listed hit kept", check: "no-var", params: "", folder: NV, answer: Ok((1, two_rules, b"")), listing: Ok(Some(&["example.js"])), only: &[], want: Ok(vec![no_var_hit()]), args: Some(NO_VAR_ARGS), counted: true },
        Row { name: "unlisted hit dropped", check: "no-var", params: "", folder: NV, answer: Ok((1, two_rules, b"")), listing: Ok(Some(&["eslint.config.mjs"])), only: &[], want: Ok(vec![]), args: Some(NO_VAR_ARGS), counted: true },
        Row { name: "nothing linted", check: "no-var", params: "", folder: NV, answer: Ok((0, include_bytes!("fixtures/no_files.json"), b"")), listing: Ok(None), only: &[], want: no_file(), args: Some(NO_VAR_ARGS), counted: true },
        Row { name: "nothing listed linted", check: "no-var", params: "", folder: NV, answer: Ok((1, two_rules, b"")), listing: Ok(Some(&["notes.txt"])), only: &[], want: no_file(), args: Some(NO_VAR_ARGS), counted: true },
        Row { name: "linted files outside the rule's paths", check: "no-var", params: "paths = [\"src/**\"]\n", folder: NV, answer: Ok((1, two_rules, b"")),
              listing: Ok(Some(&["eslint.config.mjs", "example.js"])), only: &[], want: no_file(), args: Some(NO_VAR_ARGS), counted: true },
        Row { name: "fatal", check: "no-var", params: "", folder: FAT, answer: Ok((1, include_bytes!("fixtures/fatal.json"), EMPTY_CONFIG_WARNING.as_bytes())), listing: Ok(None), only: &[],
              want: Err(Stop::Failed { code: Some(1), stderr: "eslint could not parse broken.js: Parsing error: Unexpected token =".into() }), args: Some(NO_VAR_ARGS), counted: true },
        Row { name: "unknown check", check: "no-such-rule-xyz", params: "", folder: NV, answer: Ok((2, b"", include_bytes!("fixtures/unknown_core.txt"))), listing: Ok(None), only: &[],
              want: Err(Stop::UnknownCheck { said: "TypeError: Key \"rules\": Key \"no-such-rule-xyz\": Could not find \"no-such-rule-xyz\" in plugin \"@\".".into() }),
              args: Some(&[FIXED[0], FIXED[1], FIXED[2], FIXED[3], FIXED[4], FIXED[5], "--rule", "{\"no-such-rule-xyz\":\"error\"}", "."]), counted: true },
        Row { name: "a param", check: "no-var", params: "params = { option = 1 }\n", folder: NV, answer: Ok((1, two_rules, b"")), listing: Ok(None), only: &[],
              want: Err(Stop::Failed { code: None, stderr: "eslint param option: an eslint rule takes no params".into() }), args: None, counted: false },
    ];
    let mut failed = Vec::new();
    for row in &rows {
        let (got, runs, raw_chars) = run_row(row);
        let want_runs: Vec<Vec<OsString>> = row.args.iter().map(|args| args.iter().map(OsString::from).collect()).collect();
        if got != row.want || runs != want_runs || raw_chars.is_some() != row.counted {
            failed.push((row.name, got, runs, raw_chars));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:#?}");

    let case = "two 17,000-character names exceed 32,767; both batches contribute hits in order";
    let folder = Path::new(NV);
    let file = RuleFile::parse(
        "version = 1\n[[rule]]\nid = \"e\"\nengine = \"eslint\"\ncheck = \"no-var\"\nfix = \"f\"\npaths = [\"src/**\"]\n", folder,
    ).unwrap();
    let only = [RelPath::new(&format!("src/{}.js", "a".repeat(17_000))), RelPath::new(&format!("lib/{}.js", "b".repeat(17_000)))];
    let run = |cmd: &Cmd| {
        let path = cmd.args.last().unwrap().to_str().unwrap().strip_prefix("./").unwrap();
        let stdout = serde_json::json!([{
            "filePath": format!("{NV}/{path}"), "messages": [{"ruleId": "no-var", "message": "unexpected var"}],
            "suppressedMessages": []
        }]);
        Ok(Output { code: Some(1), stdout: stdout.to_string().into_bytes(), stderr: vec![] })
    };
    let host = Host {
        ports: crate::fake_ports::fake_ports(), run: &run, on_path: &|_| false, raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &only, settings: &[],
    };
    let expected = only.clone().map(|path| Hit { path, line: None, col: None, what: "unexpected var".into() });
    assert_eq!(run_eslint_with(&|_| Ok(None), &ESLINT, &file.rules[0], folder, &host), Ok(expected.to_vec()), "{case}");
}
