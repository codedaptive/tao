// codechi:test zit
use super::run_check_savings_tests::{check, checked, world};
use crate::app::CheckWorld;
use crate::CheckArgs;
use engines::RuleRun;
use ports::{CommitDetails, Person};
use ports_fakes::{FakeClock, FakeFiles, FakeRepo};
use report::{ApprovalCheck, Oid, ReportPorts};
use rules::{Engine, Finding, Kind, RelPath, Rule, RuleFile, RuleOutcome, Severity};
use serde_json::json;
use std::cell::Cell;
use std::path::{Path, PathBuf};

const HEX: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const SWIFT_WHY: &str = "disables legacy_name; cctao cannot tell whether one is another name SwiftLint accepts for force_cast, so files under ios may not be checked for it";
const GIT_WHY: &str = "git gave this changed file no added lines (a .gitattributes -diff, binary or diff= driver, or only removed lines), so the change check saw none in it";

#[test]
fn run_check_renders_head_uncertainty_without_changing_exit() {
    let id = ports::Oid(HEX.into());
    let person = Person { name: "A".into(), email: "a@example.invalid".into(), date: "1700000000 +0000".into() };
    let details = CommitDetails { tree: ports::Oid("tree".into()), parents: vec![], author: person.clone(), committer: person, message: "base".into() };
    let repo = FakeRepo::new().with_commit(id.clone(), details, vec![])
        .with_copy(PathBuf::from("/repo"), id, vec![], vec![], vec![], vec![]);
    let files = FakeFiles::new().with_folder("/repo");
    let clock = FakeClock::new(0);
    let ports = ReportPorts { repo: &repo, files: &files, clock: &clock };
    let read = |_: &Path| {
        let mut file = RuleFile::new(PathBuf::from("/repo"));
        file.rules = vec![Rule::new("swift", Engine::SwiftLint, "force_cast"), Rule::new("change", Engine::Git, "change-adds")];
        Ok(file)
    };
    let at_base_calls = Cell::new(0);
    let at_base = |_: &RuleFile, _: &Path, _: &[RelPath], _: &str, ids: &[String], _: &mut dyn std::io::Write| {
        assert_eq!(ids, &["swift"]);
        at_base_calls.set(at_base_calls.get() + 1);
        checked(vec![RuleRun::new("swift".into(), Engine::SwiftLint, RuleOutcome::Findings(vec![]), None)
            .with_uncertain(vec![engines::Uncertain { rule: "swift".into(), engine: Engine::SwiftLint, path: RelPath::new("base/.swiftlint.yml"), why: "base only".into() }])])
    };
    for (name, json_output, base) in [("json", true, false), ("text", false, false), ("compared base", true, true)] {
        at_base_calls.set(0);
        let args = CheckArgs { json: json_output, base: base.then(|| "main".into()), ..CheckArgs::default() };
        let head = |with_uncertain: bool| {
            let swift = RuleRun::new("swift".into(), Engine::SwiftLint, RuleOutcome::Findings(vec![Finding::new(
                "swift", (Engine::SwiftLint, Kind::Quality, Severity::Error), RelPath::new("ios/a.swift"), 1, None, "force cast", "Fix it.",
            )]), None);
            let git = RuleRun::new("change".into(), Engine::Git, RuleOutcome::Findings(vec![]), None);
            if with_uncertain {
                vec![
                    swift.with_uncertain(vec![engines::Uncertain { rule: "swift".into(), engine: Engine::SwiftLint, path: RelPath::new("ios/.swiftlint.yml"), why: SWIFT_WHY.into() }]),
                    git.with_uncertain(vec![engines::Uncertain { rule: "change".into(), engine: Engine::Git, path: RelPath::new("data.txt"), why: GIT_WHY.into() }]),
                ]
            } else { vec![swift, git] }
        };
        let runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(head(true));
        let clean_runs = |_: &RuleFile, _: &Path, _: &[RelPath], _: Option<&str>| checked(head(false));
        let w = CheckWorld {
            files: &files, toplevel: &|_| Ok(PathBuf::from("/repo")), read: &read, env: &|_| None,
            rev_parse: &|_, _| Ok(Oid::parse(HEX)), approvals: &|_, _, _, _| Ok(ApprovalCheck::default()),
            run_rules: &runs, run_rules_at_base: &at_base,
            build_report: &|r, o, b, n, c| report::build_report_with_no_files_checked(r, o, b, n, c, &ports),
            build_report_compared: &|r, o, b, f, n, c| report::build_report_compared_checked(r, o, b, f, n, c, &ports),
            ..world()
        };
        let (code, out, err) = check(&args, &w);
        let (clean_code, _, clean_err) = check(&args, &CheckWorld { run_rules: &clean_runs, ..w });
        assert_eq!((code, err.as_str()), (clean_code, ""), "{name}: {out}");
        assert_eq!(clean_err, "", "{name}");
        if json_output {
            let value: serde_json::Value = serde_json::from_str(&out).unwrap();
            assert_eq!(value["uncertain"], json!([
                {"rule":"change", "engine":"git", "path":"data.txt", "why":GIT_WHY},
                {"rule":"swift", "engine":"swiftlint", "path":"ios/.swiftlint.yml", "why":SWIFT_WHY}
            ]), "{name}");
            assert_eq!(value["counts"]["uncertain"], 2, "{name}");
        } else {
            assert!(out.lines().any(|line| line == format!("uncertain: data.txt (change): {GIT_WHY}")), "{name}: {out}");
            assert!(out.lines().any(|line| line == format!("uncertain: ios/.swiftlint.yml (swift): {SWIFT_WHY}")), "{name}: {out}");
            let counts = out.lines().find(|line| line.contains(" exceptions in force, ")).expect("counts line");
            assert!(counts.ends_with(", 2 uncertain"), "{name}: {counts}");
        }
        assert_eq!(at_base_calls.get(), if base { 2 } else { 0 }, "{name}");
    }
}
