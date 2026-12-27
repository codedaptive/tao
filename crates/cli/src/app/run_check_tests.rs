// codechi:test zit
use super::integration::run_check_savings_tests::{assert_counts_tail, without_counts_tail};
use super::{run_check, BaseError, CheckWorld, RuffNotRead};
use crate::{CheckArgs, UsageError};
use engines::ruff::{SettingsSilenced, SilencerSource};
use engines::{CheckedRules, NotAvailableCause, RuleRun};
use ports::RepoError;
use report::{ApprovalCheck, Failed, NotAvailable, Oid, Report, ReportError};
use rules::{ApprovalsBy, Engine, Exception, Finding, Kind, Problem, RelPath, RuleFile, RuleOutcome, Severity};
use serde_json::json;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

const TEXT: &str = "version = 1
owner = \"core\"
[[rule]]
id = \"q\"
engine = \"ruff\"
check = \"F401\"
fix = \"Remove the import.\"
[[rule]]
id = \"s\"
engine = \"ast-grep\"
kind = \"security\"
check = \"no-eval\"
fix = \"Do not eval.\"
";

const HEX: &str = "0123456789abcdef0123456789abcdef01234567";

type Outcomes = Vec<(String, RuleOutcome)>;
type NoFiles = Vec<(String, String)>;

fn top(_: &Path) -> Result<PathBuf, RepoError> {
    Ok(PathBuf::from("/repo"))
}

fn there(_: &Path) -> bool {
    true
}

fn read(path: &Path) -> Result<RuleFile, Vec<Problem>> {
    assert_eq!(path, Path::new("/repo/tao.toml"));
    Ok(RuleFile::parse(TEXT, Path::new("/repo")).unwrap())
}

/// The rule file as cctao prints it: `/repo` joined with `tao.toml` in the platform's separator,
/// `/repo/tao.toml` on unix.
fn rule_file() -> String {
    Path::new("/repo").join("tao.toml").display().to_string()
}

fn no_runs(_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>) -> CheckedRules {
    CheckedRules { runs: vec![], engines: vec![] }
}

fn clean(_: &RuleFile, _: Outcomes, _: Option<(&Path, &Oid)>, _: NoFiles, _: &ApprovalCheck) -> Result<Report, ReportError> {
    Ok(report(vec![], vec![]))
}

fn world() -> CheckWorld<'static> {
    CheckWorld {
        files: Box::leak(Box::new(ports_fakes::FakeFiles::new())),
        toplevel: &top,
        exists: &there,
        read: &read,
        rev_parse: &|_, _| unreachable!("rev_parse"),
        run_rules: &no_runs,
        run_rules_at_base: &|_, _, _, _, _, _| CheckedRules { runs: vec![], engines: vec![] },
        availability: &|_, _| engines::Availability::Available,
        ruff_project_rule: &|_, _| Ok(None),
        ruff_not_read: &|_, _, _| super::RuffNotRead::default(),
        silenced_by_settings: &|_, _, _, _, _| Ok(vec![]),
        build_report: &clean,
        build_report_compared: &|_, _, _, _, _, _| Ok(report(vec![], vec![])),
        approvals: &|_, _, _, _| unreachable!("approvals"),
        home: &|| None,
        now: &|| 0,
        env: &|_| None,
        bound: crate::StateBound::DEFAULT,
    }
}

fn report(findings: Vec<Finding>, not_available: Vec<NotAvailable>) -> Report {
    Report { findings, not_available, ..Default::default() }
}

fn quality_error() -> Finding {
    let mut f = Finding::new(
        "q",
        (Engine::Ruff, Kind::Quality, Severity::Error),
        RelPath::new("a.py"),
        7,
        Some(3),
        "unused import",
        "Remove the import.",
    );
    f.owner = Some("core".to_string());
    f
}

/// Runs `cctao check` in /repo; (exit, out, err).
fn check(args: &CheckArgs, world: &CheckWorld) -> (u8, String, String) {
    check_in(args, world, Path::new("/repo"))
}

fn check_in(args: &CheckArgs, world: &CheckWorld, cwd: &Path) -> (u8, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_check(args, cwd, world, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

/// As text: exit 2, nothing on stdout, `stderr` on stderr. Under --json: exit 2, the same stderr, `object` on stdout.
fn assert_usage_error(args: CheckArgs, world: &CheckWorld, stderr: &str, object: serde_json::Value) {
    assert_eq!(check(&args, world), (2, String::new(), stderr.to_string()));
    let (code, out, err) = check(&CheckArgs { json: true, ..args }, world);
    assert_eq!((code, err.as_str()), (2, stderr));
    assert!(out.ends_with("}\n"), "{out}");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&out).unwrap(), object);
}

#[test]
fn json_usage_error_reports_output_failure_after_usage() {
    let w = CheckWorld { exists: &|_| false, ..world() };
    let mut out = super::failing_out::FailingOut::after(5);
    let mut err = Vec::new();
    let code = run_check(&CheckArgs { json: true, ..CheckArgs::default() }, Path::new("/repo"), &w, &mut out, &mut err);
    assert_eq!(code, 2);
    let err = String::from_utf8(err).unwrap();
    assert!(err.contains("tao.toml"), "{err}");
    assert!(err.ends_with("cctao: cannot write the report: disk full\n"), "{err}");
    assert_eq!(out.written.len(), 5);
}

#[test]
fn run_check_newer_engine_rows() {
    let warning = concat!("cctao: warning: ruff 0.18.0 is newer than cctao ", env!("CARGO_PKG_VERSION"),
        " was tested with (0.17); its findings may differ\n");
    for (version, json, tested, expected_err, expected_engine) in [
        ("0.18.0", true, false, warning, ""),
        ("0.18.0", false, false, warning, "engines: ruff 0.18.0 (untested)"),
        ("0.17.4", true, true, "", ""),
        ("0.17.4", false, true, "", "engines: ruff 0.17.4"),
    ] {
        let run_rules = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| CheckedRules {
            runs: vec![],
            engines: vec![engines::EngineVersion { engine: Engine::Ruff, version: Some(version.to_owned()) }],
        };
        let w = CheckWorld { run_rules: &run_rules, ..world() };
        let (code, out, err) = check(&CheckArgs { json, ..CheckArgs::default() }, &w);
        assert_eq!(code, 0, "{version} json={json}");
        assert!(!out.contains("cctao: warning:"), "{out}");
        if json {
            let value: serde_json::Value = serde_json::from_str(&out).unwrap();
            assert_eq!(value["engines"][0]["engine"], "ruff");
            assert_eq!(value["engines"][0]["tested"], tested, "{version}");
        } else {
            assert_eq!(out.lines().filter(|line| line.starts_with("engines:")).collect::<Vec<_>>(), vec![expected_engine], "{out}");
        }
        assert_eq!(err, expected_err, "{version} json={json}");
    }
}

#[test]
fn outside_a_repository_is_a_usage_error() {
    let w = CheckWorld {
        toplevel: &|_| Err(RepoError::NotAWorkingCopy),
        read: &|_| unreachable!("read"),
        run_rules: &|_, _, _, _| unreachable!("run_rules"),
        ..world()
    };
    assert_usage_error(
        CheckArgs::default(),
        &w,
        "cctao: not in a git repository: /repo\nnext: Run cctao inside a git repository, or pass --rules <path>.\n",
        json!({
            "error": "not in a git repository: /repo",
            "exit": 2,
            "next": "Run cctao inside a git repository, or pass --rules <path>.",
        }),
    );
}

#[test]
fn rule_file_problems_are_listed_with_exit_2() {
    let broken = |_: &Path| {
        let what = "version must be 1".to_string();
        Err(vec![Problem { line: 1, col: 11, what, fix: "Write version = 1.".to_string() }])
    };
    let w = CheckWorld { read: &broken, run_rules: &|_, _, _, _| unreachable!("run_rules"), ..world() };
    let rf = rule_file();
    assert_eq!(
        check(&CheckArgs::default(), &w),
        (
            2,
            format!(
                "{rf}:1:11  version must be 1  Write version = 1.\n\
                 next: fix each problem listed for {rf}\n"
            ),
            String::new()
        )
    );
    let (code, out, err) = check(&CheckArgs { json: true, ..CheckArgs::default() }, &w);
    assert_eq!((code, err.as_str()), (2, ""));
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&out).unwrap(),
        json!({
            "rule_file": rf,
            "problems": [{"line": 1, "col": 11, "what": "version must be 1", "fix": "Write version = 1."}],
            "exit": 2,
            "next": format!("fix each problem listed for {rf}"),
        })
    );
}

#[test]
fn a_path_outside_the_rule_files_folder_is_a_usage_error() {
    let w = CheckWorld { run_rules: &|_, _, _, _| unreachable!("run_rules"), ..world() };
    let args = CheckArgs { paths: vec![PathBuf::from("/elsewhere/x.py")], ..CheckArgs::default() };
    assert_usage_error(
        args,
        &w,
        "cctao: /elsewhere/x.py is not under the rule file's folder /repo\n\
         next: Pass paths inside /repo, or pass --rules with the rule file that covers them.\n",
        json!({
            "error": "/elsewhere/x.py is not under the rule file's folder /repo",
            "exit": 2,
            "next": "Pass paths inside /repo, or pass --rules with the rule file that covers them.",
        }),
    );
}

#[test]
fn a_base_naming_no_commit_is_a_usage_error_before_any_engine_runs() {
    let w = CheckWorld { rev_parse: &|_, _| Ok(None), run_rules: &|_, _, _, _| unreachable!("run_rules"), ..world() };
    let args = CheckArgs { base: Some("nosuchrev".to_string()), ..CheckArgs::default() };
    assert_usage_error(
        args,
        &w,
        "cctao: base 'nosuchrev' does not name a commit\n\
         next: Pass a commit, branch or tag that exists, e.g. --base main.\n",
        json!({
            "error": "base 'nosuchrev' does not name a commit",
            "exit": 2,
            "next": "Pass a commit, branch or tag that exists, e.g. --base main.",
        }),
    );
}

#[test]
fn a_report_that_cannot_be_built_is_a_usage_error() {
    let fails = |_: &RuleFile, _: Outcomes, _: Option<(&Path, &Oid)>, _: NoFiles, _: &ApprovalCheck| {
        Err(ReportError::Folder { folder: PathBuf::from("/repo"), why: "not inside /top".to_string() })
    };
    let w = CheckWorld { build_report: &fails, ..world() };
    assert_usage_error(
        CheckArgs::default(),
        &w,
        "cctao: cannot build the report: rule file folder /repo: not inside /top\n\
         next: Check that the rule file's folder is inside the repository and git runs here.\n",
        json!({
            "error": "cannot build the report: rule file folder /repo: not inside /top",
            "exit": 2,
            "next": "Check that the rule file's folder is inside the repository and git runs here.",
        }),
    );
}

#[test]
fn kind_security_passes_only_the_security_rules_to_run_rules() {
    let ids = RefCell::new(Vec::new());
    let run_rules = |rf: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
        ids.borrow_mut().extend(rf.rules.iter().map(|r| r.id.clone()));
        CheckedRules { runs: vec![], engines: vec![] }
    };
    let w = CheckWorld { run_rules: &run_rules, ..world() };
    let (code, _, _) = check(&CheckArgs { kind: Some(Kind::Security), ..CheckArgs::default() }, &w);
    assert_eq!(code, 0);
    assert_eq!(*ids.borrow(), vec!["s".to_string()]);
}

#[test]
fn paths_reach_run_rules_as_paths_under_the_folder_and_outcomes_reach_the_report() {
    let seen = RefCell::new(None);
    let run_rules = |_: &RuleFile, repo: &Path, only: &[RelPath], _: Option<&str>| {
        *seen.borrow_mut() = Some((repo.to_path_buf(), only.to_vec()));
        let outcome = RuleOutcome::Findings(vec![]);
        CheckedRules { runs: vec![RuleRun::new("q".to_string(), Engine::Ruff, outcome, None)], engines: vec![] }
    };
    let build_report = |_: &RuleFile, outcomes: Outcomes, _: Option<(&Path, &Oid)>, _: NoFiles, _: &ApprovalCheck| {
        assert_eq!(outcomes, vec![("q".to_string(), RuleOutcome::Findings(vec![]))]);
        Ok(report(vec![], vec![]))
    };
    let w = CheckWorld { run_rules: &run_rules, build_report: &build_report, ..world() };
    let args = CheckArgs { paths: vec![PathBuf::from("src/a.py"), PathBuf::from("./b.py")], ..CheckArgs::default() };
    assert_eq!(check(&args, &w).0, 0);
    assert_eq!(
        *seen.borrow(),
        Some((PathBuf::from("/repo"), vec![RelPath::new("src/a.py"), RelPath::new("b.py")]))
    );
}

#[test]
fn the_rules_with_no_files_reach_the_report_as_rule_and_why_in_run_order() {
    let run_rules = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
        let run = |id: &str| RuleRun::new(id.to_string(), Engine::ShellCheck, RuleOutcome::Findings(vec![]), None);
        let runs = vec![run("a").with_no_files("why-a"), run("b"), run("c").with_no_files("why-c")];
        CheckedRules { runs, engines: vec![] }
    };
    let seen = RefCell::new(None);
    let build_report = |_: &RuleFile, _: Outcomes, _: Option<(&Path, &Oid)>, no_files: NoFiles, _: &ApprovalCheck| {
        *seen.borrow_mut() = Some(no_files);
        Ok(report(vec![], vec![]))
    };
    let w = CheckWorld { run_rules: &run_rules, build_report: &build_report, ..world() };
    assert_eq!(check(&CheckArgs::default(), &w).0, 0);
    let expected = vec![("a".to_string(), "why-a".to_string()), ("c".to_string(), "why-c".to_string())];
    assert_eq!(*seen.borrow(), Some(expected));
}

#[test]
fn the_base_resolves_at_the_top_and_its_commit_reaches_the_run_and_the_report() {
    let tops = Cell::new(0);
    let toplevel = |_: &Path| {
        tops.set(tops.get() + 1);
        Ok(PathBuf::from("/repo"))
    };
    let revs = RefCell::new(Vec::new());
    let rev_parse = |top: &Path, rev: &str| {
        revs.borrow_mut().push((top.to_path_buf(), rev.to_string()));
        Ok(Oid::parse(HEX))
    };
    let run_bases = RefCell::new(Vec::new());
    let base_repos = RefCell::new(Vec::new());
    let run_rules = |_: &RuleFile, _: &Path, _: &[RelPath], base: Option<&str>| {
        run_bases.borrow_mut().push(base.map(str::to_string));
        let run = RuleRun::new("q".into(), Engine::Ruff, RuleOutcome::Findings(vec![quality_error()]), None);
        CheckedRules { runs: vec![run], engines: vec![] }
    };
    let run_rules_at_base = |_: &RuleFile, repo: &Path, _: &[RelPath], _: &str, _: &[String], err: &mut dyn std::io::Write| {
        base_repos.borrow_mut().push(repo.to_path_buf());
        let _ = err.write_all(b"base \x1b\n");
        CheckedRules { runs: vec![], engines: vec![] }
    };
    let plain = RefCell::new(Vec::new());
    let build_report = |_: &RuleFile, _: Outcomes, base: Option<(&Path, &Oid)>, _: NoFiles, _: &ApprovalCheck| {
        plain.borrow_mut().push(base.map(|(top, oid)| (top.to_path_buf(), oid.as_str().to_string())));
        Ok(report(vec![], vec![]))
    };
    let compared = RefCell::new(Vec::new());
    let build_report_compared = |_: &RuleFile, _: Outcomes, (top, oid): (&Path, &Oid), _: Vec<Finding>, _: NoFiles, _: &ApprovalCheck| {
        compared.borrow_mut().push((top.to_path_buf(), oid.as_str().to_string()));
        Ok(report(vec![], vec![]))
    };
    let w = CheckWorld {
        toplevel: &toplevel,
        rev_parse: &rev_parse,
        run_rules: &run_rules,
        run_rules_at_base: &run_rules_at_base,
        build_report: &build_report,
        build_report_compared: &build_report_compared,
        approvals: &|_, _, _, _| Ok(ApprovalCheck::default()),
        ..world()
    };
    let main = || vec![(PathBuf::from("/repo"), "main".to_string())];
    let at = || (PathBuf::from("/repo"), HEX.to_string());
    type Row = (&'static str, Option<&'static str>, bool, usize, Vec<(PathBuf, String)>, Option<String>);
    type Reports = (Vec<Option<(PathBuf, String)>>, Vec<(PathBuf, String)>);
    let rows: Vec<(Row, Reports)> = vec![
        (("no base: git asked only for the rule file", None, false, 1, vec![], None), (vec![None], vec![])),
        (("--base main", Some("main"), false, 2, main(), Some(HEX.to_string())), (vec![], vec![at()])),
        (("--base main --added-lines", Some("main"), true, 2, main(), Some(HEX.to_string())), (vec![Some(at())], vec![])),
    ];
    for ((name, base, added_lines, expected_tops, expected_revs, expected_run_base), (expected_plain, expected_compared)) in rows {
        tops.set(0);
        revs.borrow_mut().clear();
        run_bases.borrow_mut().clear();
        base_repos.borrow_mut().clear();
        plain.borrow_mut().clear();
        compared.borrow_mut().clear();
        let args = CheckArgs { base: base.map(str::to_string), added_lines, ..CheckArgs::default() };
        let result = check_in(&args, &w, Path::new("/repo/src"));
        assert_eq!(result.0, 0, "{name}");
        let expected_base_repos = if base.is_some() && !added_lines { vec![PathBuf::from("/repo")] } else { vec![] };
        let expected_err = if expected_base_repos.is_empty() { "" } else { "base \\u{1b}\n" };
        assert_eq!(result.2, expected_err, "{name}");
        assert_eq!(*base_repos.borrow(), expected_base_repos, "{name}");
        assert_eq!(tops.get(), expected_tops, "{name}");
        assert_eq!(*revs.borrow(), expected_revs, "{name}");
        assert_eq!(*run_bases.borrow(), vec![expected_run_base], "{name}");
        assert_eq!(*plain.borrow(), expected_plain, "{name}");
        assert_eq!(*compared.borrow(), expected_compared, "{name}");
    }
}

#[test]
fn a_rule_failed_on_the_base_exits_5_and_names_added_lines_next() {
    let run_rules = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
        let q = RuleRun::new("q".to_string(), Engine::Ruff, RuleOutcome::Findings(vec![quality_error()]), None);
        CheckedRules { runs: vec![q], engines: vec![] }
    };
    let run_rules_at_base = |_: &RuleFile, _: &Path, _: &[RelPath], _: &str, _: &[String], _: &mut dyn std::io::Write| {
        let outcome = RuleOutcome::Failed {
            rule: "q".into(),
            engine: Engine::Ruff,
            code: Some(2),
            stderr: "boom".into(),
            errors: Vec::new(),
        };
        CheckedRules { runs: vec![RuleRun::new("q".to_string(), Engine::Ruff, outcome, None)], engines: vec![] }
    };
    let failed_report = |_: &RuleFile, outcomes: Outcomes, _: (&Path, &Oid), _: Vec<Finding>, _: NoFiles, _: &ApprovalCheck| {
        let mut r = report(vec![], vec![]);
        r.failed = report_failed(outcomes);
        r.counts.failed = r.failed.len();
        Ok(r)
    };
    let w = CheckWorld {
        rev_parse: &|_, _| Ok(Oid::parse(HEX)),
        run_rules: &run_rules,
        run_rules_at_base: &run_rules_at_base,
        build_report_compared: &failed_report,
        approvals: &|_, _, _, _| Ok(ApprovalCheck::default()),
        ..world()
    };
    let next = "see the engine output above; --added-lines checks the change without running the base";
    for json in [false, true] {
        let (code, out, err) = check(&CheckArgs { base: Some("main".to_string()), json, ..CheckArgs::default() }, &w);
        assert_eq!((code, err.as_str()), (5, ""), "json {json}");
        if json {
            let value: serde_json::Value = serde_json::from_str(&out).unwrap();
            assert_eq!(value["next"], next);
            assert_eq!(value["failed"][0]["stderr_tail"], format!("on the base {HEX}: boom"));
        } else {
            assert!(out.contains(&format!("  on the base {HEX}: boom\n")), "{out}");
            assert_eq!(out.lines().last(), Some(format!("next: {next}").as_str()), "{out}");
        }
    }
}

#[test]
fn a_clean_report_is_the_counts_then_nothing_to_do() {
    let (code, out, err) = check(&CheckArgs::default(), &world());
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(
        without_counts_tail(&out),
        "0 findings (0 errors, 0 warnings; 0 security), 0 silenced, 0 exceptions in force, 0 not available, 0 failed\n\
         next: nothing to do\n",
    );
    assert_counts_tail(&out, 0, 0);
}

#[test]
fn exit_0_with_an_uncertain_entry_names_it_in_the_next_line() {
    let run_rules = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| CheckedRules {
        runs: vec![RuleRun::new("q".to_string(), Engine::Ruff, RuleOutcome::Findings(vec![]), None)
            .with_uncertain(vec![engines::Uncertain {
                rule: "q".into(),
                engine: Engine::Ruff,
                path: RelPath::new("a.py"),
                why: "could not check file".into(),
            }])],
        engines: vec![],
    };
    let w = CheckWorld { run_rules: &run_rules, ..world() };
    for (name, json, expected) in [
        ("text", false, "next: nothing to fix in what was checked; the uncertain entries above were not checked clean"),
        ("json", true, "nothing to fix in what was checked; the entries in uncertain were not checked clean"),
    ] {
        let (code, out, err) = check(&CheckArgs { json, ..CheckArgs::default() }, &w);
        assert_eq!((code, err.as_str()), (0, ""), "{name}");
        if json {
            let value: serde_json::Value = serde_json::from_str(&out).unwrap();
            assert_eq!(value["next"], expected, "{name}");
            assert_eq!(value["exit"], 0, "{name}");
        } else {
            assert_eq!(without_counts_tail(&out).lines().last(), Some(expected), "{name}: {out}");
        }
    }
}

#[test]
fn control_escape_finding_text_and_json() {
    let original = "a\u{1b}b\rc\u{7}d\u{7f}e\u{9b}f";
    let found = |_: &RuleFile, _: Outcomes, _: Option<(&Path, &Oid)>, _: NoFiles, _: &ApprovalCheck| {
        let mut finding = quality_error();
        finding.what = original.to_owned();
        Ok(report(vec![finding], vec![]))
    };
    let w = CheckWorld { build_report: &found, ..world() };
    for (name, json) in [("text", false), ("json", true)] {
        let (code, out, err) = check(&CheckArgs { json, ..CheckArgs::default() }, &w);
        assert_eq!((code, err.as_str()), (1, ""), "{name}");
        for ch in ['\u{1b}', '\r', '\u{7}', '\u{7f}', '\u{9b}'] {
            assert!(!out.contains(ch), "{name}: {out:?}");
        }
        if json {
            let value: serde_json::Value = serde_json::from_str(&out).unwrap();
            assert_eq!(value["findings"][0]["what"], original, "{name}");
        } else {
            assert!(out.contains("a\\u{1b}b\\u{d}c\\u{7}d\\u{7f}e\\u{9b}f"), "{out:?}");
        }
    }
}

#[test]
fn control_escape_failed_engine_stderr() {
    let failed = |_: &RuleFile, _: Outcomes, _: Option<(&Path, &Oid)>, _: NoFiles, _: &ApprovalCheck| {
        let mut r = report(vec![], vec![]);
        r.failed.push(Failed { rule: "q".into(), engine: Engine::Ruff, code: Some(2),
            stderr_tail: "a\u{1b}b\rc\u{7}d\u{7f}e\u{9b}f".into() });
        r.counts.failed = 1;
        Ok(r)
    };
    let (code, out, err) = check(&CheckArgs::default(), &CheckWorld { build_report: &failed, ..world() });
    assert_eq!((code, err.as_str()), (5, ""));
    assert!(out.contains("a\\u{1b}b\\u{d}c\\u{7}d\\u{7f}e\\u{9b}f"), "{out:?}");
    for ch in ['\u{1b}', '\r', '\u{7}', '\u{7f}', '\u{9b}'] {
        assert!(!out.contains(ch), "{out:?}");
    }
}

#[test]
fn a_quality_error_exits_1_and_names_the_rule_file() {
    let found = |_: &RuleFile, _: Outcomes, _: Option<(&Path, &Oid)>, _: NoFiles, _: &ApprovalCheck| Ok(report(vec![quality_error()], vec![]));
    let (code, out, err) = check(&CheckArgs::default(), &CheckWorld { build_report: &found, ..world() });
    assert_eq!((code, err.as_str()), (1, ""));
    assert!(out.starts_with("a.py:7:3  error quality q  owner core\n"), "{out}");
    let next = format!(
        "next: fix the findings above, or add an approved [[exception]] with its expires date to {}\n",
        rule_file()
    );
    assert!(out.ends_with(&next), "{out}");
}

#[test]
fn an_absent_engine_exits_3_and_names_it() {
    let why = || "swiftlint not found on PATH".to_string();
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
        let run = |id: &str| {
            let outcome = RuleOutcome::NotAvailable { rule: id.to_string(), engine: Engine::SwiftLint, why: why() };
            RuleRun::new(id.to_string(), Engine::SwiftLint, outcome, None).with_cause(NotAvailableCause::EngineNotOnPath)
        };
        CheckedRules { runs: vec![run("s1"), run("s2")], engines: vec![] }
    };
    let absent = |_: &RuleFile, _: Outcomes, _: Option<(&Path, &Oid)>, _: NoFiles, _: &ApprovalCheck| {
        let rule = |id: &str| NotAvailable { rule: id.to_string(), engine: Engine::SwiftLint, why: why() };
        Ok(report(vec![], vec![rule("s1"), rule("s2")]))
    };
    let w = CheckWorld { run_rules: &runs, build_report: &absent, ..world() };
    let (code, out, err) = check(&CheckArgs::default(), &w);
    assert_eq!((code, err.as_str()), (3, ""));
    assert!(out.ends_with("next: install swiftlint (or run without those rules)\n"), "{out}");
}

#[test]
fn a_failed_engine_exits_5_with_its_stderr_tail_between_the_counts_and_next() {
    let failed = |_: &RuleFile, _: Outcomes, _: Option<(&Path, &Oid)>, _: NoFiles, _: &ApprovalCheck| {
        let mut r = report(vec![], vec![]);
        r.failed = vec![Failed {
            rule: "q".to_string(),
            engine: Engine::Ruff,
            code: Some(2),
            stderr_tail: "ruff: Failed to parse /repo/pyproject.toml".to_string(),
        }];
        r.counts.failed = 1;
        Ok(r)
    };
    let (code, out, err) = check(&CheckArgs::default(), &CheckWorld { build_report: &failed, ..world() });
    assert_eq!((code, err.as_str()), (5, ""));
    assert_eq!(
        without_counts_tail(&out),
        "failed: q (ruff), exit 2\n\
         0 findings (0 errors, 0 warnings; 0 security), 0 silenced, 0 exceptions in force, 0 not available, 1 failed\n\
         stderr of q (ruff):\n\
         \x20 ruff: Failed to parse /repo/pyproject.toml\n\
         next: see the engine output above\n",
    );
    assert_counts_tail(&out, 0, 0);
}

#[test]
fn json_is_one_line_with_the_report_exit_and_next_at_the_top() {
    let found = |_: &RuleFile, _: Outcomes, _: Option<(&Path, &Oid)>, _: NoFiles, _: &ApprovalCheck| Ok(report(vec![quality_error()], vec![]));
    let w = CheckWorld { build_report: &found, ..world() };
    let (code, out, err) = check(&CheckArgs { json: true, ..CheckArgs::default() }, &w);
    assert_eq!((code, err.as_str()), (1, ""));
    assert_eq!(out.lines().count(), 1, "{out}");
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(value["exit"], 1);
    assert_eq!(
        value["next"],
        format!("fix the findings above, or add an approved [[exception]] with its expires date to {}", rule_file())
    );
    assert_eq!(value["findings"][0]["rule"], "q");
    assert_eq!(value["findings"][0]["path"], "a.py");
    assert!(value["counts"].is_object(), "{out}");
    assert_eq!(value["exceptions_in_force"], 0);
}

#[test]
fn the_approval_check_reaches_the_report_and_its_errors_are_exit_2() {
    let unverified = || vec![(Exception::new("q", "a.py", "legacy", "Ann <ann@example.org>"), "no good signature".to_string())];
    let checked = || ApprovalCheck { by: Some(ApprovalsBy::Signature), checked: true, unverified: unverified() };
    let not_checked = ApprovalCheck { by: Some(ApprovalsBy::Author), checked: false, unverified: vec![] };
    let git_error = BaseError::Usage(UsageError {
        what: "git could not check approvals against base 'main': fatal: bad object".to_string(),
        fix: "Check that git runs here and that main and HEAD are commits of this repository.".to_string(),
    });
    let version_2 = Problem {
        line: 1,
        col: 11,
        what: "`version` must be 1, not 2".to_string(),
        fix: "Write `version = 1`.".to_string(),
    };
    let base_problems = BaseError::Problems(PathBuf::from("/repo/tao.toml (at main)"), vec![version_2]);
    type Row<'a> = (&'a str, Option<&'a str>, Result<ApprovalCheck, BaseError>, u8, &'a str, &'a str, Option<(&'a str, ApprovalCheck)>, usize);
    let rows: [Row; 4] = [
        ("no base: now's by, nothing checked", None, Ok(checked()), 0, "", "", Some(("build_report", not_checked)), 1),
        ("a base: the seam's check as given, to the compared report", Some("main"), Ok(checked()), 0, "", "", Some(("build_report_compared", checked())), 1),
        (
            "a base, git fails",
            Some("main"),
            Err(git_error),
            2,
            "",
            "cctao: git could not check approvals against base 'main': fatal: bad object\n\
             next: Check that git runs here and that main and HEAD are commits of this repository.\n",
            None,
            0,
        ),
        (
            "a base whose rule file has problems",
            Some("main"),
            Err(base_problems),
            2,
            "/repo/tao.toml (at main):1:11  `version` must be 1, not 2  Write `version = 1`.\n\
             next: fix each problem listed for /repo/tao.toml (at main)\n",
            "",
            None,
            0,
        ),
    ];
    for (name, base, answer, exit, stdout, stderr, reported, runs) in rows {
        let read = |_: &Path| Ok(RuleFile::parse(&format!("{TEXT}[approvals]\nby = \"author\"\n"), Path::new("/repo")).unwrap());
        let asked = RefCell::new(Vec::new());
        let approvals = |path: &Path, _: &RuleFile, oid: &Oid, rev: &str| {
            asked.borrow_mut().push((path.to_path_buf(), oid.as_str().to_string(), rev.to_string()));
            answer.clone()
        };
        let ran = Cell::new(0);
        let run_rules = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
            ran.set(ran.get() + 1);
            CheckedRules { runs: vec![], engines: vec![] }
        };
        let seen = RefCell::new(None);
        let build_report = |_: &RuleFile, _: Outcomes, _: Option<(&Path, &Oid)>, _: NoFiles, check: &ApprovalCheck| {
            *seen.borrow_mut() = Some(("build_report", check.clone()));
            Ok(report(vec![], vec![]))
        };
        let build_report_compared = |_: &RuleFile, _: Outcomes, _: (&Path, &Oid), _: Vec<Finding>, _: NoFiles, check: &ApprovalCheck| {
            *seen.borrow_mut() = Some(("build_report_compared", check.clone()));
            Ok(report(vec![], vec![]))
        };
        let w = CheckWorld {
            read: &read,
            rev_parse: &|_, _| Ok(Oid::parse(HEX)),
            run_rules: &run_rules,
            build_report: &build_report,
            build_report_compared: &build_report_compared,
            approvals: &approvals,
            ..world()
        };
        let (code, out, err) = check(&CheckArgs { base: base.map(str::to_string), ..CheckArgs::default() }, &w);
        assert_eq!((code, err.as_str()), (exit, stderr), "{name}");
        if exit == 2 {
            assert_eq!(out, stdout, "{name}");
        }
        assert_eq!(*seen.borrow(), reported, "{name}");
        assert_eq!(ran.get(), runs, "{name}");
        let expected_asked: Vec<(PathBuf, String, String)> =
            base.map(|rev| (PathBuf::from("/repo/tao.toml"), HEX.to_string(), rev.to_string())).into_iter().collect();
        assert_eq!(*asked.borrow(), expected_asked, "{name}");
    }
}

struct RuffRow {
    name: &'static str,
    kind: Option<Kind>,
    project: Result<bool, String>,
    counted: Result<Vec<SettingsSilenced>, String>,
    not_read: RuffNotRead,
    run_ids: Vec<&'static str>,
    seams_asked: usize,
    exit: u8,
    err: &'static str,
    findings: Vec<&'static str>,
    failed: serde_json::Value,
    settings_silenced: serde_json::Value,
    exceptions_in_force: usize,
}

#[test]
fn run_check_ruff_settings_rows() {
    let folder_why = "cannot resolve the rule file's folder /repo: denied";
    let why = "cannot make the stripped copy of the ruff settings /repo/pyproject.toml: denied";
    let entry = SettingsSilenced {
        source: SilencerSource::Project,
        file: PathBuf::from("/repo/pyproject.toml"),
        setting: "lint.ignore".to_string(),
        entry: "F401".to_string(),
        rule: "q".to_string(),
        silenced: 2,
    };
    let unread = RuffNotRead {
        completed: true,
        unread: vec!["sub/ruff.toml".to_string()],
        passed: vec!["pyproject.toml".to_string()],
    };
    let row = |name, kind, project, counted, not_read: &RuffNotRead| RuffRow {
        name,
        kind,
        project,
        counted,
        not_read: not_read.clone(),
        run_ids: vec!["q", "s"],
        seams_asked: 1,
        exit: 1,
        err: "",
        findings: vec!["q"],
        failed: json!([]),
        settings_silenced: json!([]),
        exceptions_in_force: 0,
    };
    let none = RuffNotRead::default();
    let rows = [
        row("no project selectors, nothing silenced, nothing unread", None, Ok(false), Ok(vec![]), &none),
        RuffRow {
            seams_asked: 0,
            exit: 5,
            findings: vec![],
            failed: json!([{"rule": "q", "engine": "ruff", "code": null, "stderr_tail": folder_why}]),
            ..row("project folder cannot be resolved", None, Err(folder_why.into()), Ok(vec![]), &none)
        },
        RuffRow { run_ids: vec!["q", "s", "ruff-project"], ..row("ruff-project reaches the run", None, Ok(true), Ok(vec![]), &none) },
        RuffRow {
            run_ids: vec!["s"],
            seams_asked: 0,
            exit: 0,
            findings: vec![],
            ..row("--kind security drops ruff-project; no ruff rule asks nothing of ruff", Some(Kind::Security), Ok(true), Err(why.to_string()), &unread)
        },
        RuffRow {
            err: "cctao: warning: ruff settings not read: sub/ruff.toml (ruff reads only pyproject.toml under --config)\n",
            ..row("the not-read line on err", None, Ok(false), Ok(vec![]), &unread)
        },
        RuffRow {
            settings_silenced: json!([{"source": "project", "file": "/repo/pyproject.toml", "setting": "lint.ignore",
                "entry": "F401", "rule": "q", "silenced": 2}]),
            exceptions_in_force: 1,
            ..row("the count's entries reach settings_silenced", None, Ok(false), Ok(vec![entry]), &none)
        },
        RuffRow {
            exit: 5,
            findings: vec![],
            failed: json!([{"rule": "q", "engine": "ruff", "code": null, "stderr_tail": why}]),
            ..row("a count that cannot be made fails the ruff rule with the why", None, Ok(false), Err(why.to_string()), &none)
        },
    ];
    for r in rows {
        let run_ids = RefCell::new(Vec::new());
        let asked = RefCell::new(Vec::new());
        let ruff_project_rule = |_: &RuleFile, repo: &Path| {
            asked.borrow_mut().push(("ruff_project_rule", repo.to_path_buf(), PathBuf::new()));
            r.project.clone().map(|selected| selected.then(|| rules::Rule::new("ruff-project", Engine::Ruff, "E711")))
        };
        let run_rules = |rf: &RuleFile, repo: &Path, _: &[RelPath], _: Option<&str>| {
            asked.borrow_mut().push(("run_rules", repo.to_path_buf(), PathBuf::new()));
            *run_ids.borrow_mut() = rf.rules.iter().map(|rule| rule.id.clone()).collect::<Vec<_>>();
            let q = rf.rules.iter().any(|rule| rule.id == "q");
            let runs = q.then(|| RuleRun::new("q".into(), Engine::Ruff, RuleOutcome::Findings(vec![quality_error()]), None));
            CheckedRules { runs: runs.into_iter().collect(), engines: vec![] }
        };
        let silenced_by_settings = |_: &RuleFile, path: &Path, repo: &Path, _: &[RelPath], _: &CheckedRules| {
            asked.borrow_mut().push(("silenced_by_settings", repo.to_path_buf(), path.to_path_buf()));
            r.counted.clone()
        };
        let ruff_not_read = |_: &RuleFile, repo: &Path, checked: &CheckedRules| {
            assert_eq!(checked.runs.iter().map(|run| run.rule.as_str()).collect::<Vec<_>>(), ["q"], "{}", r.name);
            asked.borrow_mut().push(("ruff_not_read", repo.to_path_buf(), PathBuf::new()));
            r.not_read.clone()
        };
        let w = CheckWorld {
            ruff_project_rule: &ruff_project_rule,
            run_rules: &run_rules,
            silenced_by_settings: &silenced_by_settings,
            ruff_not_read: &ruff_not_read,
            build_report: &transcribed,
            ..world()
        };
        let quiet = CheckWorld { ruff_not_read: &|_, _, _| RuffNotRead::default(), ..w };
        let args = CheckArgs { kind: r.kind, ..CheckArgs::default() };
        let (code, out, err) = check_in(&args, &w, Path::new("/repo/src"));
        assert_eq!((code, err.as_str()), (r.exit, r.err), "{}", r.name);
        assert_eq!(*run_ids.borrow(), r.run_ids, "{}", r.name);
        let mut expected_asked = vec![
            ("ruff_project_rule", PathBuf::from("/repo"), PathBuf::new()),
            ("run_rules", PathBuf::from("/repo"), PathBuf::new()),
        ];
        if r.seams_asked == 1 {
            expected_asked.push(("silenced_by_settings", PathBuf::from("/repo"), PathBuf::from("/repo/tao.toml")));
        }
        if r.run_ids.contains(&"q") {
            expected_asked.push(("ruff_not_read", PathBuf::from("/repo"), PathBuf::new()));
        }
        assert_eq!(*asked.borrow(), expected_asked, "{}", r.name);
        assert_eq!(check_in(&args, &quiet, Path::new("/repo/src")), (r.exit, out, String::new()), "{}: stdout and exit as without the line", r.name);
        let (code, out, _) = check_in(&CheckArgs { json: true, ..args }, &w, Path::new("/repo/src"));
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        let rule_ids: Vec<&str> = value["findings"].as_array().unwrap().iter().filter_map(|f| f["rule"].as_str()).collect();
        assert_eq!((code, rule_ids), (r.exit, r.findings), "{}", r.name);
        assert_eq!(value["failed"], r.failed, "{}", r.name);
        assert_eq!(value["settings_silenced"], r.settings_silenced, "{}", r.name);
        assert_eq!(value["exceptions_in_force"], r.exceptions_in_force, "{}", r.name);
    }
}

fn report_failed(outcomes: Outcomes) -> Vec<Failed> {
    let ports = report::ReportPorts {
        repo: &ports_fakes::FakeRepo::new(),
        files: &ports_fakes::FakeFiles::new(),
        clock: &ports_fakes::FakeClock::new(0),
    };
    let rules = RuleFile::new(PathBuf::from("/repo"));
    report::build_report_with_no_files_checked(&rules, outcomes, None, Vec::new(), &ApprovalCheck::default(), &ports)
        .unwrap()
        .failed
}

fn transcribed(_: &RuleFile, outcomes: Outcomes, _: Option<(&Path, &Oid)>, _: NoFiles, _: &ApprovalCheck) -> Result<Report, ReportError> {
    let mut r = report(vec![], vec![]);
    for (_, outcome) in &outcomes {
        if let RuleOutcome::Findings(found) = outcome {
            r.findings.extend(found.iter().cloned());
        }
    }
    r.failed = report_failed(outcomes);
    r.counts.failed = r.failed.len();
    Ok(r)
}
