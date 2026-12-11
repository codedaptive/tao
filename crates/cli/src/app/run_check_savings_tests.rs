//! Savings through the check seam, without disk or real engines. `world()` sets CODETEAM_SESSION, so its line is on
//! and its session is `test-session`.

use super::{run_check, CheckWorld};
use crate::CheckArgs;
use engines::{CheckedRules, RuleRun};
use ccvcslib::VcsError;
use report::{ApprovalCheck, BaseMode, Oid, Report, ReportError};
use rules::{Engine, Finding, Problem, RelPath, RuleFile, RuleOutcome};
use serde_json::json;
use std::path::{Path, PathBuf};

const CLEAN_BODY: &str = "0 findings (0 error, 0 warning; 0 security), 0 silenced, 0 exceptions in force, 0 not available, 0 failed\nnext: nothing to do\n";
/// CLEAN_BODY with every noun agreeing with its count, 0 plural (SPEC-report, the counts line): report's next form.
const CLEAN_BODY_AGREEING: &str = "0 findings (0 errors, 0 warnings; 0 security), 0 silenced, 0 exceptions in force, 0 not available, 0 failed\nnext: nothing to do\n";
const TEXT: &str = "version = 1\n[[rule]]\nid = \"q\"\nengine = \"ruff\"\ncheck = \"F401\"\nfix = \"Remove import.\"\n";

pub(super) fn output_tokens(chars: usize) -> usize { (chars + 2) / 4 }

pub(super) fn percent(saved: usize, baseline: usize) -> usize {
    (0..=100).rev().find(|p| p * baseline <= saved * 100).unwrap()
}

/// `out` with its counts line (the line starting "<n> findings (" or "<n> finding (") cut from ", 0 not applicable" to that line's end,
/// its newline kept: a whole-text compare after it pins every character but the counts that follow the failed count,
/// which `assert_counts_tail` checks, so a count report adds at the end changes no whole-text pin. Every other line,
/// and a counts line with no ", 0 not applicable", is left as it is.
pub(super) fn without_counts_tail(out: &str) -> String {
    out.split_inclusive('\n')
        .map(|line| match line.find(", 0 not applicable").filter(|_| is_counts_line(line)) {
            Some(at) => format!("{}{}", &line[..at], if line.ends_with('\n') { "\n" } else { "" }),
            None => line.to_string(),
        })
        .collect()
}

/// Asserts `out`'s counts line carries, right after its failed count, `not_applicable` not applicable and then
/// `covers_nothing` covers nothing.
pub(super) fn assert_counts_tail(out: &str, not_applicable: usize, covers_nothing: usize) {
    let tail = format!(" failed, {not_applicable} not applicable, {covers_nothing} covers nothing");
    assert!(out.lines().any(|line| is_counts_line(line) && line.contains(&tail)), "{tail:?} in {out}");
}

/// Whether `line` is report's counts line: a number, then " findings (" or, its noun agreeing with 1, " finding (".
fn is_counts_line(line: &str) -> bool {
    [" findings (", " finding ("].iter().any(|noun| {
        line.split_once(noun).is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    })
}

/// Asserts `without_counts_tail(out)` is `current` (the counts line as report prints it now) or `agreeing` (the same
/// text with its nouns agreeing with their counts), so a pin holds across report's change of the counts line.
pub(super) fn assert_either_form(out: &str, current: &str, agreeing: &str) {
    let got = without_counts_tail(out);
    assert!(got == current || got == agreeing, "got {got:?}, expected {current:?} or {agreeing:?}");
}

/// Asserts `body` is a clean report, whole: the counts line, all zero, then `next: nothing to do`, each ending in a
/// newline, in either form of the counts line; its not-applicable and covers-nothing counts are both 0.
pub(super) fn assert_clean_body(body: &str) {
    assert_either_form(body, CLEAN_BODY, CLEAN_BODY_AGREEING);
    assert_counts_tail(body, 0, 0);
}

/// The savings line of a clean text check, and the output tokens of the body printed after it.
fn clean_text(out: &str) -> (&str, usize) {
    let (line, body) = out.split_once('\n').unwrap();
    assert_clean_body(body);
    (line, output_tokens(body.chars().count()))
}

pub(super) fn run(id: &str, engine: Engine, chars: Option<usize>) -> RuleRun {
    RuleRun::new(id.into(), engine, RuleOutcome::Findings(vec![]), chars)
}

/// `runs` as the check seam returns them, naming no engine, so the report carries no engines.
pub(super) fn checked(runs: Vec<RuleRun>) -> CheckedRules {
    CheckedRules { runs, engines: vec![] }
}

fn top(_: &Path) -> Result<PathBuf, VcsError> { Ok(PathBuf::from("/repo")) }
fn read(_: &Path) -> Result<RuleFile, Vec<Problem>> { Ok(RuleFile::parse(TEXT, Path::new("/repo")).unwrap()) }
fn clean(
    _: &RuleFile,
    _: Vec<(String, RuleOutcome)>,
    _: Option<(&Path, &Oid)>,
    _: Vec<(String, String)>,
    _: &ApprovalCheck,
) -> Result<Report, ReportError> {
    Ok(Report::default())
}

/// A clean report by the comparison, as `build_report_compared_checked` marks it.
fn compared(
    _: &RuleFile,
    _: Vec<(String, RuleOutcome)>,
    _: (&Path, &Oid),
    _: Vec<Finding>,
    _: Vec<(String, String)>,
    _: &ApprovalCheck,
) -> Result<Report, ReportError> {
    Ok(Report { base_mode: Some(BaseMode::Compare), ..Report::default() })
}

pub(super) fn world() -> CheckWorld<'static> {
    CheckWorld {
        toplevel: &top, exists: &|_| true, read: &read, rev_parse: &|_, _| unreachable!(),
        run_rules: &|_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![]),
        run_rules_at_base: &|_: &RuleFile, _: &Path, _: &[RelPath], _: &str, _: &[String]| checked(vec![]),
        availability: &|_, _| engines::Availability::Available, build_report: &clean, build_report_compared: &compared,
        approvals: &|_, _, _, _| unreachable!("approvals"),
        home: &|| None, now: &|| 0, env: &|name| (name == "CODETEAM_SESSION").then(|| "test-session".to_string()),
        bound: crate::StateBound::DEFAULT,
    }
}

pub(super) fn check(args: &CheckArgs, world: &CheckWorld) -> (u8, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_check(args, Path::new("/repo"), world, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

/// The printed JSON line without its `"saved"` member, and that member parsed.
pub(super) fn printed_body(stdout: &str) -> (String, serde_json::Value) {
    let line = stdout.strip_suffix('\n').unwrap();
    assert!(!line.contains('\n'), "stdout must end with exactly one newline");
    let mut value: serde_json::Value = serde_json::from_str(stdout).unwrap();
    let saved = value.as_object_mut().unwrap().remove("saved").unwrap();
    let needle = format!("\"saved\":{saved}");
    assert_eq!(line.matches(&needle).count(), 1, "the printed saved is not compact, or appears twice");
    let (before, after) = line.split_once(&needle).unwrap();
    let body = if let Some(before) = before.strip_suffix(',') {
        format!("{before}{after}")
    } else {
        format!("{before}{}", after.strip_prefix(',').unwrap())
    };
    assert_eq!(serde_json::from_str::<serde_json::Value>(&body).unwrap(), value);
    (body, saved)
}

#[test]
fn text_line_rounds_half_up_and_precedes_the_unchanged_body() {
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, Some(2_161_007))]);
    let (code, out, err) = check(&CheckArgs::default(), &CheckWorld { run_rules: &runs, ..world() });
    assert_eq!((code, err.as_str()), (0, ""));
    let (line, body) = out.split_once('\n').unwrap();
    assert_clean_body(body);
    // Baseline 2,161,007 chars: (2,161,007 + 2) / 4 = 540,252 tok; the body's tokens come from its printed length.
    let tokens = output_tokens(body.chars().count());
    let saved = 540_252 - tokens;
    assert_eq!(line, format!("[cctao] tokens saved ≈ {},{:03} (99%) — this output ≈ {tokens} tok vs the raw output of 1 engine run(s) ≈ 540,252 tok (estimate)", saved / 1000, saved % 1000));
}

#[test]
fn the_switch_decides_the_line_and_never_the_count() {
    let rows: [(&str, &[(&str, &str)], bool); 8] = [
        ("nothing set: off by default", &[], false),
        ("CCTAO_TOKENS_SAVED=1 on", &[("CCTAO_TOKENS_SAVED", "1")], true),
        ("CCTAO_TOKENS_SAVED=0 off", &[("CCTAO_TOKENS_SAVED", "0")], false),
        ("CCTAO_TOKENS_SAVED=0 beats CODETEAM_SESSION", &[("CCTAO_TOKENS_SAVED", "0"), ("CODETEAM_SESSION", "team")], false),
        ("other CCTAO_TOKENS_SAVED ignored", &[("CCTAO_TOKENS_SAVED", "on")], false),
        ("other CCTAO_TOKENS_SAVED falls to the session", &[("CCTAO_TOKENS_SAVED", "2"), ("CODETEAM_SESSION", "team")], true),
        ("CODETEAM_SESSION plain on", &[("CODETEAM_SESSION", "team")], true),
        ("CCTAO_SESSION alone off", &[("CCTAO_SESSION", "mine")], false),
    ];
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, Some(400))]);
    for (name, vars, line) in rows {
        let env = |key: &str| vars.iter().find(|(k, _)| *k == key).map(|(_, v)| v.to_string());
        let w = CheckWorld { run_rules: &runs, env: &env, ..world() };
        let (code, out, err) = check(&CheckArgs::default(), &w);
        assert_eq!((code, err.as_str()), (0, ""), "{name}");
        if line {
            let (line, tokens) = clean_text(&out);
            assert_eq!(line, format!("[cctao] tokens saved ≈ {} ({}%) — this output ≈ {tokens} tok vs the raw output of 1 engine run(s) ≈ 100 tok (estimate)", 100 - tokens, 100 - tokens), "{name}");
        } else {
            assert_clean_body(&out);
        }
        let (code, out, err) = check(&CheckArgs { json: true, ..CheckArgs::default() }, &w);
        assert_eq!((code, err.as_str(), out.lines().count()), (0, "", 1), "{name}");
        assert!(!out.contains("[cctao]"), "{name}: {out}");
        let (_, saved) = printed_body(&out);
        assert_eq!((&saved["engine_runs"], &saved["baseline_tokens"]), (&json!(1), &json!(100)), "{name}");
    }
}

#[test]
fn no_session_counts_every_run() {
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
        checked(vec![run("a", Engine::Ruff, Some(400)), run("b", Engine::AstGrep, None), run("c", Engine::Ruff, Some(800))])
    };
    let w = CheckWorld { run_rules: &runs, env: &|_| None, ..world() };
    let (code, out, err) = check(&CheckArgs { json: true, ..CheckArgs::default() }, &w);
    assert_eq!((code, err.as_str()), (0, ""));
    let (_, saved) = printed_body(&out);
    assert_eq!(saved["counted"], json!([{"rule":"a","engine":"ruff","chars":400}, {"rule":"b","engine":"ast-grep","chars":0}, {"rule":"c","engine":"ruff","chars":800}]));
    assert_eq!((&saved["engine_runs"], &saved["baseline_chars"], &saved["baseline_tokens"]), (&json!(2), &json!(1200), &json!(300)));
}

#[test]
fn savings_floor_at_zero_when_output_exceeds_baseline() {
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, Some(4))]);
    let (_, out, _) = check(&CheckArgs::default(), &CheckWorld { run_rules: &runs, ..world() });
    let (line, tokens) = clean_text(&out);
    assert!(line.starts_with(&format!("[cctao] tokens saved ≈ 0 (0%) — this output ≈ {tokens} tok vs the raw output of 1 engine run(s) ≈ 1 tok")), "{out}");
}

#[test]
fn zero_baseline_still_prints_line_for_an_empty_run() {
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, Some(0))]);
    let (_, out, _) = check(&CheckArgs::default(), &CheckWorld { run_rules: &runs, ..world() });
    let (line, tokens) = clean_text(&out);
    assert!(line.starts_with(&format!("[cctao] tokens saved ≈ 0 (0%) — this output ≈ {tokens} tok vs the raw output of 1 engine run(s) ≈ 0 tok")), "{out}");
}

#[test]
fn only_some_counts_as_a_run_and_none_alone_has_no_line() {
    let mixed = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("a", Engine::Ruff, None), run("b", Engine::AstGrep, Some(0))]);
    let (_, out, _) = check(&CheckArgs::default(), &CheckWorld { run_rules: &mixed, ..world() });
    let (line, tokens) = clean_text(&out);
    assert!(line.starts_with(&format!("[cctao] tokens saved ≈ 0 (0%) — this output ≈ {tokens} tok vs the raw output of 1 engine run(s) ≈ 0 tok")), "{out}");
    let none = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("a", Engine::Ruff, None)]);
    let (code, out, err) = check(&CheckArgs::default(), &CheckWorld { run_rules: &none, ..world() });
    assert_eq!((code, err.as_str()), (0, ""));
    assert_clean_body(&out);
}

#[test]
fn usage_error_prints_no_savings_line() {
    let w = CheckWorld { toplevel: &|_| Err(VcsError::NotAWorkingCopy), run_rules: &|_, _, _, _| unreachable!(), now: &|| unreachable!(), ..world() };
    let (code, out, _) = check(&CheckArgs::default(), &w);
    assert_eq!(code, 2);
    assert_eq!(out, "");
}

#[test]
fn rule_file_problems_exit_without_a_savings_line() {
    let broken = |_: &Path| Err(vec![Problem { line: 1, col: 1, what: "bad version".into(), fix: "Use version 1.".into() }]);
    let w = CheckWorld { read: &broken, run_rules: &|_, _, _, _| unreachable!(), now: &|| unreachable!(), ..world() };
    let (code, out, _) = check(&CheckArgs::default(), &w);
    assert_eq!(code, 2);
    assert!(out.contains("bad version"), "{out}");
    assert!(!out.contains("tokens saved"), "{out}");
}

#[test]
fn text_counts_unicode_report_characters_not_bytes() {
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, Some(400))]);
    let report = |_: &RuleFile, _: Vec<(String, RuleOutcome)>, _: Option<(&Path, &Oid)>, _: Vec<(String, String)>, _: &ApprovalCheck| {
        Ok(Report {
            failed: vec![report::Failed { rule: "q".into(), engine: Engine::Ruff, code: Some(1), stderr_tail: "é≈日本".into() }],
            ..Report::default()
        })
    };
    let (code, out, err) = check(&CheckArgs::default(), &CheckWorld { run_rules: &runs, build_report: &report, ..world() });
    assert_eq!((code, err.as_str()), (5, ""));
    let (line, body) = out.split_once('\n').unwrap();
    let chars = body.chars().count();
    assert!(line.contains(&format!("this output ≈ {} tok", output_tokens(chars))), "{line}");
    // é is 2 UTF-8 bytes, ≈ 日 本 3 each: 7 bytes more than their 4 characters.
    assert_eq!(body.len() - chars, 7);
    assert_eq!(output_tokens(192), 48);
}

#[test]
fn json_counts_unicode_report_characters_not_bytes() {
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("q", Engine::Ruff, Some(400))]);
    let report = |_: &RuleFile, _: Vec<(String, RuleOutcome)>, _: Option<(&Path, &Oid)>, _: Vec<(String, String)>, _: &ApprovalCheck| {
        Ok(Report {
            failed: vec![report::Failed { rule: "q".into(), engine: Engine::Ruff, code: Some(1), stderr_tail: "é≈日本".into() }],
            ..Report::default()
        })
    };
    let (code, out, err) = check(&CheckArgs { json: true, ..CheckArgs::default() }, &CheckWorld { run_rules: &runs, build_report: &report, ..world() });
    assert_eq!((code, err.as_str()), (5, ""));
    let mut value: serde_json::Value = serde_json::from_str(&out).unwrap();
    let saved = value.as_object_mut().unwrap().remove("saved").unwrap();
    let body = value.to_string();
    let chars = body.chars().count();
    assert_eq!(output_tokens(303), 76);
    assert_eq!(saved["output_chars"], chars);
    assert_eq!(saved["output_tokens"], output_tokens(chars));
    assert_eq!(body.len() - chars, 7);
    assert_eq!(out.chars().count(), chars + "\"saved\":".chars().count() + saved.to_string().chars().count() + 2);
}

#[test]
fn json_has_exact_saved_object_and_one_report_without_the_text_line() {
    let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(vec![run("a", Engine::Ruff, None), run("b", Engine::AstGrep, Some(0)), run("c", Engine::Ruff, Some(2_161_007))]);
    let (code, out, err) = check(&CheckArgs { json: true, ..CheckArgs::default() }, &CheckWorld { run_rules: &runs, ..world() });
    assert_eq!((code, err.as_str(), out.lines().count()), (0, "", 1));
    let mut value: serde_json::Value = serde_json::from_str(&out).unwrap();
    let saved = value.as_object_mut().unwrap().remove("saved").unwrap();
    let chars = value.to_string().chars().count();
    let tokens = output_tokens(chars);
    let tokens_saved = 540_252usize.saturating_sub(tokens);
    assert_eq!(output_tokens(231), 58);
    assert_eq!(percent(35, 93), 37);
    assert_eq!(saved, json!({
        "counted": [{"rule":"a","engine":"ruff","chars":0}, {"rule":"b","engine":"ast-grep","chars":0}, {"rule":"c","engine":"ruff","chars":2161007}],
        "engine_runs":2, "baseline_chars":2161007, "output_chars":chars, "baseline_tokens":540252,
        "output_tokens":tokens, "tokens_saved":tokens_saved, "percent":percent(tokens_saved, 540_252)
    }));
    assert_eq!(out.chars().count(), chars + "\"saved\":".chars().count() + saved.to_string().chars().count() + 2);
}

#[test]
fn without_counts_tail_cuts_the_counts_line_from_not_applicable_to_its_end() {
    let rows = [
        (
            "the whole tail is cut, the next line kept",
            "0 findings (0 error, 0 warning; 0 security), 0 silenced, 0 exceptions in force, 0 not available, 0 failed, 0 not applicable, 0 covers nothing, 2 expired\nnext: nothing to do\n",
            "0 findings (0 error, 0 warning; 0 security), 0 silenced, 0 exceptions in force, 0 not available, 0 failed\nnext: nothing to do\n",
        ),
        (
            "the agreeing form's 0 line is cut the same way",
            "0 findings (0 errors, 0 warnings; 0 security), 0 silenced, 0 exceptions in force, 0 not available, 0 failed, 0 not applicable, 0 covers nothing, 2 expired\nnext: nothing to do\n",
            "0 findings (0 errors, 0 warnings; 0 security), 0 silenced, 0 exceptions in force, 0 not available, 0 failed\nnext: nothing to do\n",
        ),
        (
            "the agreeing form's 1 finding line is cut the same way",
            "a.py:7:3  error quality q  owner core\n1 finding (1 error, 0 warnings; 0 security), 0 silenced, 1 exception in force, 0 not available, 0 failed, 0 not applicable, 0 covers nothing, 0 expired\nnext: fix the findings above\n",
            "a.py:7:3  error quality q  owner core\n1 finding (1 error, 0 warnings; 0 security), 0 silenced, 1 exception in force, 0 not available, 0 failed\nnext: fix the findings above\n",
        ),
        (
            "text with no not-applicable clause is unchanged",
            "failed: q (ruff), exit 2\nnext: see the engine output above\n",
            "failed: q (ruff), exit 2\nnext: see the engine output above\n",
        ),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(name, input, expected)| {
            let got = without_counts_tail(input);
            (got != *expected).then(|| format!("{name}: got {got:?}, expected {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn a_base_run_adds_no_savings_and_no_session_key() {
    let finding = || Finding::new("q", (Engine::Ruff, rules::Kind::Quality, rules::Severity::Error), RelPath::new("a.py"), 1, None, "unused import", "Remove import.");
    let head = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| {
        checked(vec![RuleRun::new("q".into(), Engine::Ruff, RuleOutcome::Findings(vec![finding()]), Some(400))])
    };
    let base_runs = std::cell::Cell::new(0);
    let at_base = |_: &RuleFile, _: &Path, _: &[RelPath], _: &str, _: &[String]| {
        base_runs.set(base_runs.get() + 1);
        checked(vec![run("q", Engine::Ruff, Some(2_161_007))])
    };
    let w = CheckWorld {
        rev_parse: &|_, _| Ok(Oid::parse("0123456789abcdef0123456789abcdef01234567")),
        approvals: &|_, _, _, _| Ok(ApprovalCheck::default()),
        run_rules: &head,
        run_rules_at_base: &at_base,
        ..world()
    };
    let (code, out, err) = check(&CheckArgs { base: Some("main".into()), json: true, ..CheckArgs::default() }, &w);
    assert_eq!((code, err.as_str(), base_runs.get()), (0, "", 1));
    let (_, saved) = printed_body(&out);
    // Only the head's run reaches session_counts: `counted` is what it counted, and its keys are those runs' keys.
    assert_eq!(saved["counted"], json!([{"rule": "q", "engine": "ruff", "chars": 400}]));
    assert_eq!((&saved["engine_runs"], &saved["baseline_chars"], &saved["baseline_tokens"]), (&json!(1), &json!(400), &json!(100)));
}
