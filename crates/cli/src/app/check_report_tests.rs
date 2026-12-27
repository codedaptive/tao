// codechi:test zit
use super::check_report::check_report;
use super::integration::run_check_savings_tests::world;
use super::CheckWorld;
use engines::{CheckedRules, RuleRun};
use report::{ApprovalCheck, Oid, Report, ReportError};
use rules::{ApprovalsBy, Engine, Finding, Kind, RelPath, Rule, RuleFile, RuleOutcome, Severity};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

const HEX: &str = "0123456789abcdef0123456789abcdef01234567";

type Outcomes = Vec<(String, RuleOutcome)>;
type NoFiles = Vec<(String, String)>;
type BaseCall = (PathBuf, Vec<RelPath>, String, Vec<String>);
type ReportCall = (Option<(PathBuf, String)>, Outcomes, NoFiles, ApprovalCheck);
type ComparedCall = ((PathBuf, String), Outcomes, Vec<Finding>, NoFiles, ApprovalCheck);

fn rules() -> RuleFile {
    let mut rf = RuleFile::new(PathBuf::from("/repo/sub"));
    rf.rules = vec![Rule::new("q", Engine::Ruff, "F401"), Rule::new("n", Engine::Ruff, "E501")];
    rf
}

fn finding(line: u32) -> Finding {
    let what = "unused import";
    Finding::new("q", (Engine::Ruff, Kind::Quality, Severity::Error), RelPath::new("a.py"), line, None, what, "Fix it.")
}

fn skipped(rule: &str, path: &str, why: &str) -> engines::Skipped {
    engines::Skipped { rule: rule.into(), engine: Engine::Ruff, path: RelPath::new(path), why: why.into() }
}

fn head_runs(lines: &[u32]) -> Vec<RuleRun> {
    let q = RuleOutcome::Findings(lines.iter().map(|&line| finding(line)).collect());
    let n = RuleRun::new("n".to_string(), Engine::Ruff, RuleOutcome::Findings(vec![]), None).with_no_files("why-n");
    vec![
        RuleRun::new("q".to_string(), Engine::Ruff, q, None)
            .with_skipped(vec![skipped("q", "z.py", "bad indent")])
            .with_uncertain(vec![engines::Uncertain { rule: "q".into(), engine: Engine::Ruff, path: RelPath::new("z.py"), why: "q uncertain".into() }]),
        n.with_skipped(vec![skipped("n", "b.py", "missing colon")])
            .with_uncertain(vec![engines::Uncertain { rule: "n".into(), engine: Engine::Ruff, path: RelPath::new("a.py"), why: "n uncertain".into() }]),
    ]
}

fn head_outcomes(lines: &[u32]) -> Outcomes {
    head_runs(lines).into_iter().map(|run| (run.rule, run.outcome)).collect()
}

fn no_files() -> NoFiles {
    vec![("n".to_string(), "why-n".to_string())]
}

fn check() -> ApprovalCheck {
    ApprovalCheck { by: Some(ApprovalsBy::Signature), checked: true, unverified: vec![] }
}

fn top_and_hex() -> (PathBuf, String) {
    (PathBuf::from("/repo"), HEX.to_string())
}

#[test]
fn check_report_compares_against_the_base_unless_added_lines_or_no_base() {
    let base_failed = RuleOutcome::Failed {
        rule: "q".into(),
        engine: Engine::Ruff,
        code: Some(2),
        stderr: "boom".into(),
        errors: Vec::new(),
    };
    let failed_q = RuleOutcome::Failed {
        rule: "q".into(),
        engine: Engine::Ruff,
        code: None,
        stderr: format!("on the base {HEX}: boom"),
        errors: Vec::new(),
    };
    let base_call = || vec![(PathBuf::from("/repo/sub"), vec![RelPath::new("a.py")], HEX.to_string(), vec!["q".to_string()])];
    type Row = (&'static str, bool, bool, Vec<u32>, RuleOutcome, Vec<BaseCall>, Vec<ReportCall>, Vec<ComparedCall>, bool);
    let rows: Vec<Row> = vec![
        (
            "compare: the rules with findings run on the base, their findings reach the compared report",
            true,
            false,
            vec![1],
            RuleOutcome::Findings(vec![finding(5)]),
            base_call(),
            vec![],
            vec![(top_and_hex(), head_outcomes(&[1]), vec![finding(5)], no_files(), check())],
            false,
        ),
        (
            "compare with no rule to run on the base: no base run",
            true,
            false,
            vec![],
            RuleOutcome::Findings(vec![finding(5)]),
            vec![],
            vec![],
            vec![(top_and_hex(), head_outcomes(&[]), vec![], no_files(), check())],
            false,
        ),
        (
            "compare where the base run failed: the rule is Failed on the base",
            true,
            false,
            vec![1],
            base_failed,
            base_call(),
            vec![],
            vec![(top_and_hex(), vec![("q".to_string(), failed_q), head_outcomes(&[1]).remove(1)], vec![], no_files(), check())],
            true,
        ),
        (
            "added lines: the report gets the base, nothing runs on it",
            true,
            true,
            vec![1],
            RuleOutcome::Findings(vec![finding(5)]),
            vec![],
            vec![(Some(top_and_hex()), head_outcomes(&[1]), no_files(), check())],
            vec![],
            false,
        ),
        (
            "no base: the report gets none",
            false,
            false,
            vec![1],
            RuleOutcome::Findings(vec![finding(5)]),
            vec![],
            vec![(None, head_outcomes(&[1]), no_files(), check())],
            vec![],
            false,
        ),
    ];
    let oid = Oid::parse(HEX).unwrap();
    for (name, with_base, added_lines, lines, base_outcome, base_calls, report_calls, compared_calls, failed) in rows {
        let asked_base = RefCell::new(Vec::new());
        let run_rules_at_base = |_: &RuleFile, repo: &Path, only: &[RelPath], base: &str, ids: &[String], _: &mut dyn std::io::Write| {
            asked_base.borrow_mut().push((repo.to_path_buf(), only.to_vec(), base.to_string(), ids.to_vec()));
            let runs = vec![RuleRun::new("q".to_string(), Engine::Ruff, base_outcome.clone(), None)
                .with_skipped(vec![skipped("q", "base.py", "bad syntax")])
                .with_uncertain(vec![engines::Uncertain { rule: "q".into(), engine: Engine::Ruff, path: RelPath::new("base.py"), why: "base uncertain".into() }])];
            CheckedRules { runs, engines: vec![] }
        };
        let reported = RefCell::new(Vec::new());
        let build_report = |_: &RuleFile, outcomes: Outcomes, base: Option<(&Path, &Oid)>, no_files: NoFiles, check: &ApprovalCheck| {
            let at = base.map(|(top, oid)| (top.to_path_buf(), oid.as_str().to_string()));
            reported.borrow_mut().push((at, outcomes, no_files, check.clone()));
            Ok(Report::default().with_uncertain(vec![report::Uncertain { rule: "built".into(), engine: Engine::Git, path: RelPath::new("m.py"), why: "built uncertain".into() }]))
        };
        let compared = RefCell::new(Vec::new());
        let build_report_compared =
            |_: &RuleFile, outcomes: Outcomes, (top, oid): (&Path, &Oid), found: Vec<Finding>, no_files: NoFiles, check: &ApprovalCheck| {
                let at = (top.to_path_buf(), oid.as_str().to_string());
                compared.borrow_mut().push((at, outcomes, found, no_files, check.clone()));
                Ok::<_, ReportError>(Report::default().with_uncertain(vec![report::Uncertain { rule: "built".into(), engine: Engine::Git, path: RelPath::new("m.py"), why: "built uncertain".into() }]))
            };
        let w = CheckWorld {
            run_rules_at_base: &run_rules_at_base,
            build_report: &build_report,
            build_report_compared: &build_report_compared,
            ..world()
        };
        let base = with_base.then_some((Path::new("/repo"), &oid));
        let only = [RelPath::new("a.py")];
        let head = (Path::new("/repo/sub"), &only[..]);
        let (report, actual_failed) =
            check_report(&w, &rules(), head, base, added_lines, head_runs(&lines), &check(), &mut std::io::sink()).expect(name);
        assert_eq!(actual_failed, failed, "{name}");
        assert_eq!(report.counts.skipped, 2, "{name}");
        assert_eq!(
            report.skipped,
            vec![
                report::Skipped { rule: "q".into(), engine: Engine::Ruff, path: RelPath::new("z.py"), why: "bad indent".into() },
                report::Skipped { rule: "n".into(), engine: Engine::Ruff, path: RelPath::new("b.py"), why: "missing colon".into() },
            ],
            "{name}"
        );
        assert_eq!(report.counts.uncertain, 3, "{name}");
        assert_eq!(report.uncertain, vec![
            report::Uncertain { rule: "n".into(), engine: Engine::Ruff, path: RelPath::new("a.py"), why: "n uncertain".into() },
            report::Uncertain { rule: "built".into(), engine: Engine::Git, path: RelPath::new("m.py"), why: "built uncertain".into() },
            report::Uncertain { rule: "q".into(), engine: Engine::Ruff, path: RelPath::new("z.py"), why: "q uncertain".into() },
        ], "{name}");
        assert_eq!(*asked_base.borrow(), base_calls, "{name}");
        assert_eq!(*reported.borrow(), report_calls, "{name}");
        assert_eq!(*compared.borrow(), compared_calls, "{name}");
    }
}
