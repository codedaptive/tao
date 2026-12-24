// codechi:test zit
use super::{run_rules, RulesWorld};
use crate::RulesArgs;
use engines::{Availability, NoFileRule};
use ports::RepoError;
use report::Oid;
use rules::{Engine, Problem, Rule, RuleFile, Severity};
use serde_json::json;
use std::cell::Cell;
use std::path::{Path, PathBuf};

const GOOD: &str = r#"version = 1

[[rule]]
id = "lint-all"
engine = "clippy"
check = "clippy::all"
fix = "Do what clippy says."

[[exception]]
rule = "lint-all"
path = "src/legacy.rs"
reason = "Legacy."
approved = "bob 2026-11-17"
expires = "2099-12-31"
"#;

fn good(path: &Path) -> Result<RuleFile, Vec<Problem>> {
    assert_eq!(path, Path::new("/repo/tao.toml"));
    Ok(RuleFile::parse(GOOD, Path::new(".")).unwrap())
}

fn broken(_: &Path) -> Result<RuleFile, Vec<Problem>> {
    Err(vec![
        Problem { line: 1, col: 11, what: "version must be 1".to_string(), fix: "Write version = 1.".to_string() },
        Problem { line: 3, col: 1, what: "unknown key".to_string(), fix: "Remove the key.".to_string() },
    ])
}

fn repo_top(cwd: &Path) -> Result<PathBuf, RepoError> {
    assert_eq!(cwd, Path::new("/repo/src"));
    Ok(PathBuf::from("/repo"))
}

/// The rule file found at repo_top's top, as cctao prints it: `/repo` joined with `tao.toml` in the platform's
/// separator, `/repo/tao.toml` on unix.
fn rule_file() -> String {
    Path::new("/repo").join("tao.toml").display().to_string()
}

fn not_a_repository(_: &Path) -> Result<PathBuf, RepoError> {
    Err(RepoError::NotAWorkingCopy)
}

fn there(_: &Path) -> bool {
    true
}

fn all_available(_: &Rule, _: &Path) -> Availability {
    Availability::Available
}

fn all_installed(_: Engine, _: &Path) -> Availability {
    Availability::Available
}

fn tested_clippy(_: Engine, _: &Path) -> Option<String> {
    Some("0.1.95".into())
}

fn no_version(_: Engine, _: &Path) -> Option<String> {
    None
}

/// 2026-11-21 12:00:00 UTC: 20778 days (56 * 365 + 14 leap days to 2026-01-01, then 324 days to 2026-11-21) *
/// 86400 + 43200 = 1_795_219_200 + 43_200. GOOD's exception expires long after it.
fn pinned_now() -> u64 {
    1_795_262_400
}

fn rules_in_repo(
    args: RulesArgs,
    toplevel: &dyn Fn(&Path) -> Result<PathBuf, RepoError>,
    exists: &dyn Fn(&Path) -> bool,
    read: &dyn Fn(&Path) -> Result<RuleFile, Vec<Problem>>,
) -> (u8, String, String) {
    rules_with(args, toplevel, exists, read, &all_available, &all_installed, &pinned_now)
}

fn none_no_file(rf: &RuleFile, _: &Path) -> Vec<NoFileRule> {
    assert_eq!(rf.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["lint-all"]);
    Vec::new()
}

fn rules_with(
    args: RulesArgs,
    toplevel: &dyn Fn(&Path) -> Result<PathBuf, RepoError>,
    exists: &dyn Fn(&Path) -> bool,
    read: &dyn Fn(&Path) -> Result<RuleFile, Vec<Problem>>,
    availability: &dyn Fn(&Rule, &Path) -> Availability,
    installed: &dyn Fn(Engine, &Path) -> Availability,
    now: &dyn Fn() -> u64,
) -> (u8, String, String) {
    rules_in_world(args, toplevel, exists, read, availability, installed, &tested_clippy, now, &none_no_file, &no_project)
}

fn no_project(_: &RuleFile, _: &Path) -> Result<Option<Rule>, String> {
    Ok(None)
}

fn rules_in_world(
    args: RulesArgs,
    toplevel: &dyn Fn(&Path) -> Result<PathBuf, RepoError>,
    exists: &dyn Fn(&Path) -> bool,
    read: &dyn Fn(&Path) -> Result<RuleFile, Vec<Problem>>,
    availability: &dyn Fn(&Rule, &Path) -> Availability,
    installed: &dyn Fn(Engine, &Path) -> Availability,
    version: &dyn Fn(Engine, &Path) -> Option<String>,
    now: &dyn Fn() -> u64,
    no_file_rules: &dyn Fn(&RuleFile, &Path) -> Vec<NoFileRule>,
    ruff_project_rule: &dyn Fn(&RuleFile, &Path) -> Result<Option<Rule>, String>,
) -> (u8, String, String) {
    let rev_parse = |_: &Path, _: &str| -> Result<Option<Oid>, RepoError> { panic!("rev_parse must not be called") };
    let blob_at =
        |_: &Path, _: &Oid, _: &str| -> Result<Option<Vec<u8>>, RepoError> { panic!("blob_at must not be called") };
    let world = RulesWorld {
        toplevel,
        exists,
        read,
        availability,
        installed,
        version,
        now,
        rev_parse: &rev_parse,
        blob_at: &blob_at,
        commits_between: &|_, _, _| panic!("commits_between must not be called"),
        commit_details: &|_, _| panic!("commit_details must not be called"),
        commit_signature: &|_, _| panic!("commit_signature must not be called"),
        now_bytes: &|_| panic!("now_bytes must not be called"),
        no_file_rules,
        ruff_project_rule,
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_rules(&args, Path::new("/repo/src"), &world, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

fn json_args() -> RulesArgs {
    RulesArgs { json: true, ..RulesArgs::default() }
}

#[test]
fn loosened_json_next_escapes_control_characters() {
    let base = r#"version = 1
[[rule]]
id = "lint-all"
engine = "clippy"
check = "clippy::all"
fix = "Do what clippy says."
"#;
    for (case, raw, escaped) in [
        ("esc in loosened next path", "\u{1b}", r"\u001b"),
        ("nul in loosened next path", "\0", r"\u0000"),
        ("cr in loosened next path", "\r", r"\r"),
    ] {
        let name = format!("before{raw}after.toml");
        let path = Path::new("/repo/src").join(&name);
        let world = RulesWorld {
            toplevel: &repo_top,
            exists: &there,
            read: &|p| {
                assert_eq!(p, path.as_path());
                RuleFile::parse("version = 1\n", Path::new("/repo/src"))
            },
            availability: &all_available,
            installed: &all_installed,
            version: &tested_clippy,
            now: &pinned_now,
            rev_parse: &|_, _| Ok(Oid::parse("0123456789abcdef0123456789abcdef01234567")),
            blob_at: &|_, _, file| {
                assert_eq!(file, name);
                Ok(Some(base.as_bytes().to_vec()))
            },
            commits_between: &|_, _, _| Ok(Vec::new()),
            commit_details: &|_, _| unreachable!(),
            commit_signature: &|_, _| unreachable!(),
            now_bytes: &|_| None,
            no_file_rules: &none_no_file,
            ruff_project_rule: &no_project,
        };
        let args = RulesArgs {
            loosened: true, base: Some("v1".into()), json: true, rules: Some(PathBuf::from(&name)),
            ..RulesArgs::default()
        };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run_rules(&args, Path::new("/repo/src"), &world, &mut out, &mut err);
        let text = String::from_utf8(out).unwrap();
        assert_eq!(code, 1, "{case}: {text}");
        assert!(err.is_empty(), "{case}");
        let shown = path.display().to_string().replace('\\', r"\\").replace(raw, escaped);
        assert!(text.contains(&format!("undo it in {shown}")), "{case}: missing escape in next");
        assert!(!text.contains(raw), "{case}: raw control character");
        let parsed: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(parsed["exit"], 1, "{case}");
        assert_eq!(parsed["loosened"].as_array().unwrap().len(), 1, "{case}");
        assert_eq!(parsed["next"].as_str(), Some(format!("have each loosening in loosened approved, or undo it in {}", path.display()).as_str()), "{case}");
    }
}

#[test]
fn rules_reports_output_failure() {
    let world = RulesWorld {
        toplevel: &repo_top, exists: &there, read: &good, availability: &all_available,
        installed: &all_installed, version: &tested_clippy, now: &pinned_now,
        rev_parse: &|_, _| unreachable!(), blob_at: &|_, _, _| unreachable!(),
        commits_between: &|_, _, _| unreachable!(), commit_details: &|_, _| unreachable!(),
        commit_signature: &|_, _| unreachable!(), now_bytes: &|_| unreachable!(),
        no_file_rules: &none_no_file, ruff_project_rule: &no_project,
    };
    for json in [false, true] {
        let mut out = super::failing_out::FailingOut::after(5);
        let mut err = Vec::new();
        let code = run_rules(&RulesArgs { json, ..RulesArgs::default() }, Path::new("/repo/src"), &world, &mut out, &mut err);
        assert_eq!(code, 2, "json={json}");
        assert_eq!(err, b"cctao: cannot write the report: disk full\n", "json={json}");
        assert_eq!(out.written.len(), 5, "json={json}");
    }
}

#[test]
fn control_escape_reason_text_and_json() {
    let original = "a\u{1b}b\rc\u{7}d\u{7f}e\u{9b}f";
    let read = |_: &Path| {
        let mut file = RuleFile::parse(GOOD, Path::new(".")).unwrap();
        file.exceptions[0].reason = original.to_owned();
        Ok(file)
    };
    for (name, json) in [("text", false), ("json", true)] {
        let (code, out, err) = rules_in_repo(RulesArgs { json, ..RulesArgs::default() }, &repo_top, &there, &read);
        assert_eq!((code, err.as_str()), (0, ""), "{name}");
        for ch in ['\u{1b}', '\r', '\u{7}', '\u{7f}', '\u{9b}'] {
            assert!(!out.contains(ch), "{name}: {out:?}");
        }
        if json {
            let value: serde_json::Value = serde_json::from_str(&out).unwrap();
            assert_eq!(value["exceptions"][0]["reason"], original, "{name}");
        } else {
            assert!(out.contains("a\\u{1b}b\\u{d}c\\u{7}d\\u{7f}e\\u{9b}f"), "{out:?}");
        }
    }
}

#[test]
fn text_lists_the_rules_then_nothing_to_do() {
    let (code, out, err) = rules_in_repo(RulesArgs::default(), &repo_top, &there, &good);
    assert_eq!(code, 0);
    assert_eq!(
        out,
        format!(
            "rule file: {}\n\
             rules (1):\n  \
             lint-all  clippy  quality  error  paths: all files  available\n\
             not applicable (0):\n\
             exceptions in force (1):\n  \
             lint-all  src/legacy.rs  approved: bob 2026-11-17  reason: Legacy.\n\
             exceptions expired (0):\n\
             approvals: not checked (no [approvals])\n\
             next: nothing to do\n",
            rule_file()
        )
    );
    assert_eq!(err, "");
}

#[test]
fn json_lists_the_rules_with_exit_0_as_one_object() {
    let (code, out, err) = rules_in_repo(json_args(), &repo_top, &there, &good);
    assert_eq!(code, 0);
    assert!(out.ends_with("}\n"), "{out}");
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        value,
        json!({
            "rule_file": rule_file(),
            "rules": [{
                "id": "lint-all", "engine": "clippy", "kind": "quality", "severity": "error",
                "check": "clippy::all", "paths": [], "exclude": [], "kits": [], "outside_kits": [],
                "available": true, "why": null, "from_project_settings": false,
            }],
            "not_applicable": [],
            "rules_not_applicable": 0,
            "exceptions": [{
                "rule": "lint-all", "path": "src/legacy.rs", "reason": "Legacy.",
                "approved": "bob 2026-11-17",
            }],
            "exceptions_in_force": 1,
            "expired": [],
            "exceptions_expired": 0,
            "exit": 0,
            "next": "nothing to do",
        })
    );
    assert_eq!(err, "");
}

#[test]
fn text_problems_one_line_each_then_the_fix_with_exit_2() {
    let (code, out, err) = rules_in_repo(RulesArgs::default(), &repo_top, &there, &broken);
    assert_eq!(code, 2);
    let rf = rule_file();
    assert_eq!(
        out,
        format!(
            "{rf}:1:11  version must be 1  Write version = 1.\n\
             {rf}:3:1  unknown key  Remove the key.\n\
             next: fix each problem listed for {rf}\n"
        )
    );
    assert_eq!(err, "");
}

#[test]
fn json_problems_with_exit_2_and_the_fix() {
    let (code, out, _) = rules_in_repo(json_args(), &repo_top, &there, &broken);
    assert_eq!(code, 2);
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        value,
        json!({
            "rule_file": rule_file(),
            "problems": [
                {"line": 1, "col": 11, "what": "version must be 1", "fix": "Write version = 1."},
                {"line": 3, "col": 1, "what": "unknown key", "fix": "Remove the key."},
            ],
            "exit": 2,
            "next": format!("fix each problem listed for {}", rule_file()),
        })
    );
}

#[test]
fn outside_a_repository_is_an_error_on_stderr_and_nothing_on_stdout() {
    let (code, out, err) = rules_in_repo(RulesArgs::default(), &not_a_repository, &there, &good);
    assert_eq!(code, 2);
    assert_eq!(out, "");
    assert_eq!(
        err,
        "cctao: not in a git repository: /repo/src\nnext: Run cctao inside a git repository, or pass --rules <path>.\n"
    );
}

#[test]
fn a_missing_rule_file_under_json_is_also_an_object_on_stdout() {
    let (code, out, err) = rules_in_repo(json_args(), &repo_top, &|_: &Path| false, &good);
    assert_eq!(code, 2);
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        value,
        json!({
            "error": format!("no rule file at {}", rule_file()),
            "exit": 2,
            "next": "Write tao.toml at the top of the repository, or pass --rules <path>.",
        })
    );
    assert_eq!(
        err,
        format!(
            "cctao: no rule file at {}\n\
             next: Write tao.toml at the top of the repository, or pass --rules <path>.\n",
            rule_file()
        )
    );
}

#[test]
fn the_rules_flag_reads_relative_to_cwd_and_asks_for_the_top_once() {
    let calls = Cell::new(0);
    let toplevel = |cwd: &Path| -> Result<PathBuf, RepoError> {
        assert_eq!(cwd, Path::new("/repo/src"));
        calls.set(calls.get() + 1);
        Ok(PathBuf::from("/repo"))
    };
    let exists = |_: &Path| -> bool { panic!("exists must not be called") };
    let read = |p: &Path| {
        assert_eq!(p, Path::new("/repo/src/cfg/t.toml"));
        Ok(RuleFile::parse(GOOD, Path::new(".")).unwrap())
    };
    let args = RulesArgs { rules: Some(PathBuf::from("cfg/t.toml")), ..RulesArgs::default() };
    let (code, out, _) = rules_in_repo(args, &toplevel, &exists, &read);
    assert_eq!(calls.get(), 1);
    assert_eq!(code, 0);
    let flagged = Path::new("/repo/src").join("cfg/t.toml");
    assert!(out.starts_with(&format!("rule file: {}\n", flagged.display())), "{out}");
}

fn clippy_not_available(rule: &Rule, _: &Path) -> Availability {
    assert_eq!(rule.engine, Engine::Clippy);
    missing_clippy()
}

fn clippy_not_installed(engine: Engine, _: &Path) -> Availability {
    assert_eq!(engine, Engine::Clippy);
    missing_clippy()
}

fn missing_clippy() -> Availability {
    Availability::NotAvailable { why: "cargo-clippy not found on PATH".to_string() }
}

#[test]
fn text_with_an_engine_not_available_still_exits_0_with_nothing_to_do() {
    let (code, out, err) = rules_in_world(
        RulesArgs::default(), &repo_top, &there, &good, &clippy_not_available, &clippy_not_installed,
        &|_, _| panic!("absent clippy must not be probed"), &pinned_now, &none_no_file, &no_project,
    );
    assert_eq!(code, 0);
    assert_eq!(
        out,
        format!(
            "rule file: {}\n\
             rules (1):\n  \
             lint-all  clippy  quality  error  paths: all files  not available: cargo-clippy not found on PATH\n\
             not applicable (0):\n\
             exceptions in force (1):\n  \
             lint-all  src/legacy.rs  approved: bob 2026-11-17  reason: Legacy.\n\
             exceptions expired (0):\n\
             approvals: not checked (no [approvals])\n\
             next: nothing to do\n",
            rule_file()
        )
    );
    assert_eq!(err, "");
}

#[test]
fn json_with_an_engine_not_available_still_exits_0_and_says_why() {
    let (code, out, err) = rules_with(json_args(), &repo_top, &there, &good, &clippy_not_available, &clippy_not_installed, &pinned_now);
    assert_eq!(code, 0);
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(value["rules"][0]["available"], json!(false));
    assert_eq!(value["rules"][0]["why"], json!("cargo-clippy not found on PATH"));
    assert_eq!(value["exit"], json!(0));
    assert_eq!(value["next"], json!("nothing to do"));
    assert_eq!(err, "");
}

const DATES: &str = r#"version = 1

[[rule]]
id = "lint-all"
engine = "clippy"
check = "clippy::all"
fix = "Do what clippy says."

[[exception]]
rule = "lint-all"
path = "src/d.rs"
reason = "Ends on D."
approved = "bob 2026-11-01"
expires = "2026-11-30"

[[exception]]
rule = "lint-all"
path = "src/d1.rs"
reason = "Ends the day before D."
approved = "bob 2026-11-01"
expires = "2026-11-29"

[[exception]]
rule = "lint-all"
path = "src/far.rs"
reason = "Ends far later."
approved = "bob 2026-11-01"
expires = "2099-12-31"
"#;

#[test]
fn an_exception_holds_through_its_expires_day_in_utc_and_is_listed_expired_from_the_day_after() {
    let read = |_: &Path| Ok(RuleFile::parse(DATES, Path::new(".")).unwrap());
    let d = json!({"rule": "lint-all", "path": "src/d.rs", "reason": "Ends on D.", "approved": "bob 2026-11-01"});
    let far =
        json!({"rule": "lint-all", "path": "src/far.rs", "reason": "Ends far later.", "approved": "bob 2026-11-01"});
    let d_expired = json!({"rule": "lint-all", "path": "src/d.rs", "reason": "Ends on D.",
                           "approved": "bob 2026-11-01", "expires": "2026-11-30"});
    let d1_expired = json!({"rule": "lint-all", "path": "src/d1.rs", "reason": "Ends the day before D.",
                            "approved": "bob 2026-11-01", "expires": "2026-11-29"});
    // (row, now, text exception lines, json exceptions, json expired)
    let rows = [
        (
            // D = 2026-11-30 at 23:59:59 UTC: 20787 days (56 * 365 + 14 leap days to 2026-01-01, then 333 days to
            // 2026-11-30) * 86400 + 86399 = 1_795_996_800 + 86_399.
            "on D, its last second",
            1_796_083_199_u64,
            "exceptions in force (2):\n  \
             lint-all  src/d.rs  approved: bob 2026-11-01  reason: Ends on D.\n  \
             lint-all  src/far.rs  approved: bob 2026-11-01  reason: Ends far later.\n\
             exceptions expired (1):\n  \
             lint-all  src/d1.rs  expires: 2026-11-29  approved: bob 2026-11-01  reason: Ends the day before D.\n\
             approvals: not checked (no [approvals])\n",
            json!([d, far]),
            json!([d1_expired]),
        ),
        (
            // D+1 = 2026-12-01 at 00:00:01 UTC: 20788 days * 86400 + 1 = 1_796_083_200 + 1.
            "on D+1, its second second",
            1_796_083_201_u64,
            "exceptions in force (1):\n  \
             lint-all  src/far.rs  approved: bob 2026-11-01  reason: Ends far later.\n\
             exceptions expired (2):\n  \
             lint-all  src/d.rs  expires: 2026-11-30  approved: bob 2026-11-01  reason: Ends on D.\n  \
             lint-all  src/d1.rs  expires: 2026-11-29  approved: bob 2026-11-01  reason: Ends the day before D.\n\
             approvals: not checked (no [approvals])\n",
            json!([far]),
            json!([d_expired, d1_expired]),
        ),
    ];
    let rf = rule_file();
    for (row, now, lines, in_force, expired) in rows {
        let clock = || now;
        let (code, out, _) = rules_with(RulesArgs::default(), &repo_top, &there, &read, &all_available, &all_installed, &clock);
        assert_eq!(code, 0, "{row}");
        let expected = format!(
            "rule file: {rf}\n\
             rules (1):\n  \
             lint-all  clippy  quality  error  paths: all files  available\n\
             not applicable (0):\n\
             {lines}next: nothing to do\n"
        );
        assert_eq!(out, expected, "{row}");
        let (code, out, _) = rules_with(json_args(), &repo_top, &there, &read, &all_available, &all_installed, &clock);
        assert_eq!(code, 0, "{row}");
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(value["exceptions_in_force"], json!(in_force.as_array().unwrap().len()), "{row}");
        assert_eq!(value["exceptions"], in_force, "{row}");
        assert_eq!(value["exceptions_expired"], json!(expired.as_array().unwrap().len()), "{row}");
        assert_eq!(value["expired"], expired, "{row}");
    }
}

/// A rule file built in code: `tm-x` and the repository's own `own`, both clippy, in that order.
fn baseline_and_own(_: &Path) -> Result<RuleFile, Vec<Problem>> {
    let tm_x = Rule::new("tm-x", Engine::Clippy, "check");
    let own = Rule { position: 1, ..Rule::new("own", Engine::Clippy, "check") };
    Ok(RuleFile { rules: vec![tm_x, own], ..RuleFile::new(PathBuf::from(".")) })
}

#[test]
fn listing_asks_about_each_rule_in_the_rule_file_folder() {
    let availability = |rule: &Rule, folder: &Path| {
        assert_eq!(folder, Path::new("/repo/src/."));
        match rule.id.as_str() {
            "tm-x" => Availability::Available,
            "own" => Availability::NotAvailable { why: "needs newer clippy".to_string() },
            other => panic!("unexpected rule {other}"),
        }
    };
    let (code, out, _) = rules_in_world(
        json_args(), &repo_top, &there, &baseline_and_own, &availability, &all_installed, &no_version, &pinned_now,
        &|_, _| Vec::new(), &no_project,
    );
    assert_eq!(code, 0);
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    let rules = &value["rules"];
    assert_eq!(rules[0]["id"], "tm-x");
    assert_eq!(rules[0]["available"], true);
    assert_eq!(rules[1]["id"], "own");
    assert_eq!(rules[1]["available"], false);
    assert_eq!(rules[1]["why"], "needs newer clippy");
}

#[test]
fn listing_warns_once_per_engine_without_changing_output() {
    let newer = concat!(
        "cctao: warning: clippy 99.0.0 is newer than cctao ", env!("CARGO_PKG_VERSION"),
        " was tested with (0.1.95); its findings may differ\n"
    );
    let older = concat!(
        "cctao: warning: clippy 0.1.94 is older than cctao ", env!("CARGO_PKG_VERSION"),
        " was tested with (0.1.95); its findings may differ\n"
    );
    let unreadable = "cctao: warning: cannot read clippy's version; its findings may differ\n";
    let available: fn(&Rule, &Path) -> Availability = all_available;
    let needs_newer = |_: &Rule, _: &Path| Availability::NotAvailable { why: "needs newer clippy".into() };
    let rows = [
        ("newer text", Some("99.0.0"), false, newer, available),
        ("newer json", Some("99.0.0"), true, newer, available),
        ("older text", Some("0.1.94"), false, older, available),
        ("older with no available rules", Some("0.1.94"), false, older, needs_newer),
        ("tested text", Some("0.1.95"), false, "", available),
        ("tested json", Some("0.1.95"), true, "", available),
        ("unreadable text", None, false, unreadable, available),
        ("unreadable json", None, true, unreadable, available),
    ];
    let no_files = |_: &RuleFile, _: &Path| Vec::new();
    for (row, probed, json, expected, availability) in rows {
        let calls = Cell::new(0);
        let version = |engine, folder: &Path| {
            assert_eq!(engine, Engine::Clippy, "{row}");
            assert_eq!(folder, Path::new("/repo/src").join("."), "{row}");
            calls.set(calls.get() + 1);
            probed.map(str::to_string)
        };
        let args = || RulesArgs { json, ..RulesArgs::default() };
        let (code, out, err) = rules_in_world(
            args(), &repo_top, &there, &baseline_and_own, &availability, &all_installed, &version, &pinned_now, &no_files,
            &no_project,
        );
        let (baseline_code, baseline_out, baseline_err) = rules_in_world(
            args(), &repo_top, &there, &baseline_and_own, &availability, &all_installed, &tested_clippy, &pinned_now, &no_files,
            &no_project,
        );
        assert_eq!(calls.get(), 1, "{row}");
        assert_eq!(code, 0, "{row}");
        assert_eq!(baseline_code, 0, "{row}");
        assert_eq!(baseline_err, "", "{row}");
        assert_eq!(err, expected, "{row}");
        if json {
            let value: serde_json::Value = serde_json::from_str(&out).unwrap();
            let baseline: serde_json::Value = serde_json::from_str(&baseline_out).unwrap();
            assert_eq!(value, baseline, "{row}");
        } else {
            assert_eq!(out, baseline_out, "{row}");
        }
    }
}

#[test]
fn the_rules_the_no_file_seam_settles_at_top_are_listed_not_applicable_with_its_why() {
    let flags = |rf: &RuleFile, folder: &Path| -> Vec<NoFileRule> {
        assert_eq!(rf.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["tm-x", "own"]);
        assert_eq!(folder, Path::new("/repo"));
        ["tm-x", "own"]
            .map(|id| NoFileRule { rule: id.to_string(), engine: Engine::Clippy, why: "no file here".to_string() })
            .to_vec()
    };
    let run = |args| {
        rules_in_world(
            args, &repo_top, &there, &baseline_and_own, &all_available, &all_installed, &no_version, &pinned_now, &flags, &no_project,
        )
    };
    let (code, out, _) = run(RulesArgs::default());
    assert_eq!(code, 0);
    assert_eq!(
        out,
        format!(
            "rule file: {}\n\
             rules (2):\n  \
             tm-x  clippy  quality  error  paths: all files  available\n  \
             own  clippy  quality  error  paths: all files  available\n\
             not applicable (1):\n  \
             tm-x  clippy  no file here\n\
             exceptions in force (0):\n\
             exceptions expired (0):\n\
             approvals: not checked (no [approvals])\n\
             next: nothing to do\n",
            rule_file()
        )
    );
    let (code, out, _) = run(json_args());
    assert_eq!(code, 0);
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(value["not_applicable"], json!([{"rule": "tm-x", "engine": "clippy", "why": "no file here"}]));
    assert_eq!(value["rules_not_applicable"], json!(1));
}

#[test]
fn the_project_ruff_rule_is_listed_marked_and_counted_when_the_seam_gives_one() {
    let line =
        "  ruff-project  ruff  quality  warning  paths: all files  available  (from the project's ruff settings)\n";
    let rows = [
        ("project selectors", Ok(true), 2, line, None),
        ("no project selectors", Ok(false), 1, "", None),
        (
            "project folder cannot be resolved",
            Err("cannot resolve the rule file's folder /repo: denied"),
            1,
            "",
            Some("cctao: warning: ruff project settings not read: cannot resolve the rule file's folder /repo: denied"),
        ),
    ];
    let project_warnings = |err: &str| -> Vec<String> {
        err.lines().filter(|l| l.starts_with("cctao: warning: ruff project settings not read: ")).map(str::to_string).collect()
    };
    for (row, selects, count, project_line, warning) in rows {
        let warning: Vec<String> = warning.into_iter().map(str::to_string).collect();
        let project = |rf: &RuleFile, repo: &Path| -> Result<Option<Rule>, String> {
            assert_eq!(rf.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["lint-all"], "{row}");
            assert_eq!(repo, Path::new("/repo"), "{row}");
            Ok(selects?.then(|| Rule { severity: Severity::Warning, ..Rule::new("ruff-project", Engine::Ruff, "E,F") }))
        };
        let no_files = |rf: &RuleFile, repo: &Path| -> Vec<NoFileRule> {
            assert_eq!(repo, Path::new("/repo"), "{row}");
            let expected: &[&str] = if count == 2 { &["lint-all", "ruff-project"] } else { &["lint-all"] };
            assert_eq!(rf.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), expected, "{row}");
            Vec::new()
        };
        let (code, out, err) = rules_in_world(
            RulesArgs::default(), &repo_top, &there, &good, &all_available, &all_installed, &no_version, &pinned_now, &no_files,
            &project,
        );
        assert_eq!((code, project_warnings(&err)), (0, warning.clone()), "{row}");
        assert_eq!(
            out,
            format!(
                "rule file: {}\n\
                 rules ({count}):\n  \
                 lint-all  clippy  quality  error  paths: all files  available\n\
                 {project_line}\
                 not applicable (0):\n\
                 exceptions in force (1):\n  \
                 lint-all  src/legacy.rs  approved: bob 2026-11-17  reason: Legacy.\n\
                 exceptions expired (0):\n\
                 approvals: not checked (no [approvals])\n\
                 next: nothing to do\n",
                rule_file()
            ),
            "{row}"
        );
        let (code, out, err) = rules_in_world(
            json_args(), &repo_top, &there, &good, &all_available, &all_installed, &no_version, &pinned_now, &no_files, &project,
        );
        assert_eq!((code, project_warnings(&err)), (0, warning.clone()), "{row}");
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(value["rules"][0]["from_project_settings"], json!(false), "{row}");
        assert_eq!(value["rules"].as_array().unwrap().len(), count, "{row}");
        if count == 2 {
            assert_eq!(value["rules"][1]["id"], "ruff-project", "{row}");
            assert_eq!(value["rules"][1]["from_project_settings"], json!(true), "{row}");
        }
    }
}
