// codechi:test zut
use super::{parse_shellcheck, run_shellcheck_with, shellcheck_refusal, shellcheck_version};
use crate::entry::{Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use crate::host::Host;
use crate::types::{Hit, Stop};
use crate::Skipped;
use ports::{Cmd, Output, ProcError};
use rules::{Engine, RelPath, Rule, RuleFile};
use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

type Got = Result<Vec<Hit>, Stop>;

const FOLDER: &str = "/no/such/engines-zut-folder";
const LIST: &str = "# source: test\n# version: 9.9.9\nSC2086\nSC2250\n";

fn entry(params: Params) -> Entry {
    Entry {
        name: "shellcheck",
        engine: Engine::ShellCheck,
        program: "shellcheck",
        needs: &["shellcheck"],
        never: None,
        args: &[],
        pick: Pick::None,
        params,
        config: None,
        rule_config: RuleConfig::Taken,
        after: &[],
        narrow: Narrow::Cannot,
        version: Some(VersionProbe { args: &["--version"], read: shellcheck_version, wrap: None }),
        lines: &[],
        since: &[],
        refuse: shellcheck_refusal,
        rule_alias: crate::entry::no_alias,
        unknown: |_: &Output, _: &str| None,
        read: parse_shellcheck,
        run: |_, _, _, _| Ok(Vec::new()),
    }
}

pub(super) fn rule(check: &str, extra: &str) -> Rule {
    let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"shellcheck\"\ncheck = \"{check}\"\nfix = \"f\"\n{extra}");
    RuleFile::parse(&text, Path::new(FOLDER)).unwrap().rules.remove(0)
}

fn answer(code: i32, stdout: &[u8], stderr: &[u8]) -> Output {
    Output { code: Some(code), stdout: stdout.to_vec(), stderr: stderr.to_vec() }
}

/// What the fake host answers to every run: the check run's output.
pub(super) struct Answers {
    pub(super) check: Output,
}

pub(super) fn answers() -> Answers {
    Answers { check: answer(1, include_bytes!("fixtures/sc2086.json"), b"") }
}

fn run(
    flow: impl Fn(&Entry, &Rule, &Path, &Host) -> Result<Vec<Hit>, Stop>,
    entry: &Entry,
    rule: &Rule,
    answers: &Answers,
) -> (Got, Vec<Cmd>, Option<usize>, Vec<Skipped>) {
    let ran = RefCell::new(Vec::new());
    let host_run = |cmd: &Cmd| -> Result<Output, ProcError> {
        ran.borrow_mut().push(cmd.clone());
        Ok(answers.check.clone())
    };
    let raw_chars = Cell::new(None);
    let skipped = Cell::new(Vec::new());
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &host_run, on_path: &|_| true, raw_chars: &raw_chars, skipped: &skipped, uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    let got = flow(entry, rule, Path::new(FOLDER), &host);
    (got, ran.into_inner(), raw_chars.get(), skipped.take())
}

pub(super) fn listed(
    codes: &str,
    scripts: Result<Vec<PathBuf>, Stop>,
    rule: &Rule,
    answers: &Answers,
) -> (Got, Vec<Cmd>, Option<usize>, Vec<PathBuf>) {
    let asked = RefCell::new(Vec::new());
    let list = |folder: &Path| {
        asked.borrow_mut().push(folder.to_path_buf());
        scripts.clone()
    };
    let flow = |entry: &Entry, rule: &Rule, folder: &Path, host: &Host| run_shellcheck_with(codes, &list, entry, rule, folder, host);
    let (got, ran, raw_chars, _) = run(flow, &entry(Params::Args(&[])), rule, answers);
    (got, ran, raw_chars, asked.into_inner())
}

fn scripts() -> Result<Vec<PathBuf>, Stop> {
    Ok(vec![PathBuf::from("a.sh"), PathBuf::from("b.sh")])
}

fn with_list(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Got {
    run_shellcheck_with(LIST, &|_| scripts(), entry, rule, folder, host)
}

fn programs(ran: &[Cmd]) -> Vec<OsString> {
    ran.iter().map(|cmd| cmd.program.clone()).collect()
}

fn os(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

fn failed(stderr: &str) -> Got {
    Err(Stop::Failed { code: None, stderr: stderr.to_string() })
}

#[test]
fn a_list_that_cannot_be_read_fails() {
    let (got, ran, _, asked) = listed("SC2086\n", scripts(), &rule("SC2086", ""), &answers());
    assert_eq!(got, failed("cctao's list of shellcheck codes cannot be read: no \"# source:\" line"));
    assert!(ran.is_empty(), "{ran:?}");
    assert!(asked.is_empty(), "{asked:?}");
}

#[test]
fn a_code_not_in_the_list_is_not_listed_and_nothing_runs() {
    let (got, ran, raw_chars, asked) = listed(LIST, scripts(), &rule("SC9999", ""), &answers());
    assert_eq!(asked, vec![PathBuf::from(FOLDER)]);
    let said = "SC9999 is not in cctao's list of shellcheck codes (taken from shellcheck 9.9.9)";
    assert_eq!(got, Err(Stop::NotListed { said: said.to_string() }));
    assert!(ran.is_empty(), "{ran:?}");
    assert_eq!(raw_chars, None);
}

#[test]
fn a_leading_zero_code_is_not_in_the_list_so_it_is_not_listed_and_nothing_runs() {
    let (got, ran, raw_chars, _) = run(with_list, &entry(Params::Args(&[])), &rule("SC02086", ""), &answers());
    let said = "SC02086 is not in cctao's list of shellcheck codes (taken from shellcheck 9.9.9)";
    assert_eq!(got, Err(Stop::NotListed { said: said.to_string() }));
    assert!(ran.is_empty(), "{ran:?}");
    assert_eq!(raw_chars, None);
}

#[test]
fn run_shellcheck_with_refuses_an_oversized_file_list_before_launch() {
    let stem = "a".repeat(16_384);
    let paths = vec![PathBuf::from(format!("{stem}1.sh")), PathBuf::from(format!("{stem}2.sh"))];
    let (got, ran, _, _) = listed(LIST, Ok(paths), &rule("SC2086", ""), &answers());
    assert!(ran.is_empty(), "two 16,384-character stems exceed 32,767");
    assert_eq!(got, failed("shellcheck: could not run: the command line exceeds the 32,767-character limit"));
}

#[test]
fn no_shell_files_is_no_files_and_nothing_runs() {
    let (got, ran, raw_chars, asked) = listed(LIST, Ok(vec![]), &rule("SC2086", ""), &answers());
    assert_eq!(got, Err(Stop::NoFiles { why: "no file its engine checks".to_string() }));
    assert_eq!(asked, vec![PathBuf::from(FOLDER)]);
    assert!(ran.is_empty(), "{ran:?}");
    assert_eq!(raw_chars, None);
}

#[test]
fn scripts_outside_the_rules_paths_are_no_files_and_nothing_runs() {
    let only_run_sh = Ok(vec![PathBuf::from("scripts/run.sh")]);
    let (got, ran, raw_chars, asked) = listed(LIST, only_run_sh, &rule("SC2086", "paths = [\"docs/**\"]\n"), &answers());
    assert_eq!(got, Err(Stop::NoFiles { why: "no file its engine checks".to_string() }));
    assert_eq!(asked, vec![PathBuf::from(FOLDER)]);
    assert!(ran.is_empty(), "{ran:?}");
    assert_eq!(raw_chars, None);
}

#[test]
fn a_script_inside_the_rules_paths_reaches_the_check_run() {
    let only_run_sh = Ok(vec![PathBuf::from("scripts/run.sh")]);
    let (got, ran, raw_chars, _) = listed(LIST, only_run_sh, &rule("SC2086", "paths = [\"scripts/**\"]\n"), &answers());
    assert_eq!(programs(&ran), os(&["shellcheck"]));
    assert_eq!(ran[0].args, os(&["-f", "json1", "--enable=all", "--norc", "--", "scripts/run.sh"]));
    let hit = Hit {
        path: RelPath::new("quote.sh"),
        line: Some(3),
        col: Some(6),
        what: "Double quote to prevent globbing and word splitting.".to_string(),
    };
    assert_eq!(got, Ok(vec![hit]));
    assert_eq!(raw_chars, Some(408));
}

#[test]
fn the_scripts_reach_the_check_run_which_is_read_and_counted_once() {
    let (got, ran, raw_chars, asked) = listed(LIST, scripts(), &rule("SC2086", ""), &answers());
    assert_eq!(asked, vec![PathBuf::from(FOLDER)]);
    assert_eq!(programs(&ran), os(&["shellcheck"]));
    assert_eq!(ran[0].args, os(&["-f", "json1", "--enable=all", "--norc", "--", "a.sh", "b.sh"]));
    assert_eq!(ran[0].cwd, Some(PathBuf::from(FOLDER)));
    let hit = Hit {
        path: RelPath::new("quote.sh"),
        line: Some(3),
        col: Some(6),
        what: "Double quote to prevent globbing and word splitting.".to_string(),
    };
    assert_eq!(got, Ok(vec![hit]));
    assert_eq!(raw_chars, Some(408));
}

#[test]
fn the_rules_config_is_the_rcfile() {
    let (_, ran, _, _) = run(with_list, &entry(Params::Args(&[])), &rule("SC2086", "config = \"x.rc\"\n"), &answers());
    assert_eq!(ran[0].args, os(&["-f", "json1", "--enable=all", "--rcfile=x.rc", "--", "a.sh", "b.sh"]));
}

#[test]
fn a_failed_listing_stops_before_the_check_run() {
    let stop = Stop::Failed { code: Some(128), stderr: "fatal: x".to_string() };
    let (got, ran, raw_chars, _) = listed(LIST, Err(stop), &rule("SC2086", ""), &answers());
    assert_eq!(got, Err(Stop::Failed { code: Some(128), stderr: "fatal: x".to_string() }));
    assert!(ran.is_empty(), "{ran:?}");
    assert_eq!(raw_chars, None);
}

#[test]
fn a_check_run_that_is_not_json_is_the_parse_failure() {
    for (stderr, expected) in [
        ("", "shellcheck printed no JSON findings: not json"),
        ("cannot read input\n", "cannot read input\n"),
    ] {
        let answers = Answers { check: answer(1, b"not json", stderr.as_bytes()) };
        let (got, _, _, _) = run(with_list, &entry(Params::Args(&[])), &rule("SC2086", ""), &answers);
        assert_eq!(got, Err(Stop::Failed { code: Some(1), stderr: expected.into() }), "{stderr:?}");
    }
}

#[test]
fn a_code_not_in_the_list_with_no_script_is_no_files_not_not_listed() {
    let cases: [(Result<Vec<PathBuf>, Stop>, &str); 2] = [
        (Ok(vec![]), ""),
        (Ok(vec![PathBuf::from("scripts/run.sh")]), "paths = [\"docs/**\"]\n"),
    ];
    for (scripts, scope) in cases {
        let (got, ran, raw_chars, asked) = listed(LIST, scripts, &rule("SC9999", scope), &answers());
        assert_eq!(got, Err(Stop::NoFiles { why: "no file its engine checks".to_string() }), "{scope}");
        assert_eq!(asked, vec![PathBuf::from(FOLDER)]);
        assert!(ran.is_empty(), "{ran:?}");
        assert_eq!(raw_chars, None);
    }
}

#[test]
fn unparsed_scripts_fail_only_when_the_rule_has_no_other_script() {
    let mixed = include_bytes!("fixtures/unparsed_script.json").as_slice();
    let broken = Skipped {
        rule: "r".into(), engine: Engine::ShellCheck, path: RelPath::new("broken.sh"),
        why: "SC1073 Couldn't parse this double quoted string. Fix to allow more checks.".into(),
    };
    let hits = vec![Hit {
        path: RelPath::new("quote.sh"), line: Some(3), col: Some(6),
        what: "Double quote to prevent globbing and word splitting.".into(),
    }];
    for (scope, only, scripts, stdout, expected, skips) in [
        ("", vec![], ["broken.sh", "quote.sh"], mixed, Ok(hits.clone()), vec![broken.clone()]),
        ("", vec![RelPath::new("other.sh")], ["broken.sh", "quote.sh"], mixed, Ok(hits), vec![broken.clone()]),
        (
            "paths = [\"broken.sh\"]", vec![], ["broken.sh", "quote.sh"], mixed,
            Err(Stop::Failed {
                code: Some(1),
                stderr: "shellcheck could not parse any script the rule checks, so nothing was checked: broken.sh: SC1073 Couldn't parse this double quoted string. Fix to allow more checks.".into(),
            }),
            vec![broken],
        ),
        (
            "paths = [\"a.sh\"]", vec![], ["a.sh", "b.sh"],
            br#"{"comments":[
                {"file":"a.sh","line":1,"column":1,"level":"error","code":1071,"message":"Unsupported shell."},
                {"file":"b.sh","line":2,"column":1,"level":"error","code":1072,"message":"Missing quote."}
            ]}"#,
            Err(Stop::Failed {
                code: Some(1),
                stderr: "shellcheck could not parse any script the rule checks, so nothing was checked: a.sh: SC1071 Unsupported shell.".into(),
            }),
            vec![
                Skipped { rule: "r".into(), engine: Engine::ShellCheck, path: RelPath::new("a.sh"), why: "SC1071 Unsupported shell.".into() },
                Skipped { rule: "r".into(), engine: Engine::ShellCheck, path: RelPath::new("b.sh"), why: "SC1072 Missing quote.".into() },
            ],
        ),
        (
            "paths = [\"*.sh\"]", vec![], ["a.sh", "b.sh"],
            br#"{"comments":[
                {"file":"b.sh","line":2,"column":1,"level":"error","code":1072,"message":"Missing quote."},
                {"file":"a.sh","line":1,"column":1,"level":"error","code":1071,"message":"Unsupported shell."}
            ]}"#,
            Err(Stop::Failed {
                code: Some(1),
                stderr: "shellcheck could not parse any script the rule checks, so nothing was checked: b.sh: SC1072 Missing quote.; a.sh: SC1071 Unsupported shell.".into(),
            }),
            vec![
                Skipped { rule: "r".into(), engine: Engine::ShellCheck, path: RelPath::new("b.sh"), why: "SC1072 Missing quote.".into() },
                Skipped { rule: "r".into(), engine: Engine::ShellCheck, path: RelPath::new("a.sh"), why: "SC1071 Unsupported shell.".into() },
            ],
        ),
    ] {
        let answers = Answers { check: answer(1, stdout, b"") };
        let list = |_: &Path| Ok(scripts.map(PathBuf::from).to_vec());
        let flow = |entry: &Entry, rule: &Rule, folder: &Path, host: &Host| {
            run_shellcheck_with(LIST, &list, entry, rule, folder, &Host { only: &only, ..*host })
        };
        let (got, _, _, skipped) = run(flow, &entry(Params::Args(&[])), &rule("SC2086", scope), &answers);
        assert_eq!((got, skipped), (expected, skips), "{scope} {only:?}");
    }
}
