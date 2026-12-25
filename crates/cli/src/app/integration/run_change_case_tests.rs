// codechi:test zit
use super::real_ports::real_ports;
use super::real_report_ports::real_report_ports;
use super::{home::Home, run_case_tests::cases};
use crate::app::{run_change_case::run_change_case, BaselineWorld};
use crate::output::CaseVerdict;
use engines::{CheckedRules, NotAvailableCause, RuleRun};
use rules::{CaseFile, Engine, ExpectedFinding, Finding, Kind, RelPath, Rule, RuleCases, RuleFile, RuleOutcome, Severity};
use std::cell::{Cell, RefCell};
use std::io;
use std::path::{Path, PathBuf};

#[test]
fn conditions_change_failures() {
    for (case, commits, runs, token) in [
        ("passing write", 0, 0, "a.py"), ("change write", 1, 1, "a.py"),
        ("compare", 1, 2, "compare"), ("cleanup", 1, 2, "not available"),
    ] {
        let home = Home::new();
        let committed = Cell::new(0);
        let checked = Cell::new(0);
        let world = BaselineWorld {
            repo: &ports_fakes::FakeRepo::new().with_copy(
                home.0.clone(), ports::Oid("a".repeat(40)), vec![], vec![], vec![], vec![],
            ),
            files: &ports_fakes::FakeFiles::new(),
            make_folder: &|| Ok(home.0.clone()),
            write_file: &|_, text| match (case, text) {
                ("passing write", "pass\n") | ("change write", "import os\n") => Err(io::Error::other("full")),
                _ => Ok(()),
            },
            commit_all: &|_| {
                committed.set(committed.get() + 1);
                Ok("a".repeat(40))
            },
            run_rules: &|_, _, _, _| {
                checked.set(checked.get() + 1);
                let outcome = if case == "cleanup" && checked.get() == 2 {
                    RuleOutcome::NotAvailable { rule: "q".into(), engine: Engine::Ruff, why: "not available".into() }
                } else { RuleOutcome::Findings(vec![]) };
                CheckedRules { runs: vec![RuleRun::new("q".into(), Engine::Ruff, outcome, None)], engines: vec![] }
            },
            remove_folder: &|_| if case == "cleanup" { Err(io::Error::other("busy")) } else { Ok(()) },
            ..BaselineWorld::real(real_ports(), real_report_ports())
        };
        let mut err = Vec::new();
        let got = run_change_case(&Rule::new("q", Engine::Ruff, "F401"), true, &cases(), &world, &mut err);
        assert_eq!((committed.get(), checked.get()), (commits, runs), "{case}");
        if case == "cleanup" {
            assert!(matches!(got, CaseVerdict::NotAvailable { .. }));
            assert!(String::from_utf8(err).unwrap().contains("busy"));
        } else {
            assert!(matches!(got, CaseVerdict::Broken { why } if why.contains(token)), "{case}");
        }
    }
}

struct Setup {
    top_fails: bool,
    make_fails: bool,
    commit_fails: bool,
    before: Option<RuleOutcome>,
    head: RuleOutcome,
    cause: Option<NotAvailableCause>,
}

fn found(lines: &[u32]) -> RuleOutcome {
    let place = (Engine::AstGrep, Kind::Quality, Severity::Error);
    RuleOutcome::Findings(
        lines.iter().map(|line| Finding::new("tm-sleep", place, RelPath::new("a.py"), *line, None, "w", "f")).collect(),
    )
}

fn absent() -> RuleOutcome {
    RuleOutcome::NotAvailable {
        rule: "tm-sleep".to_string(),
        engine: Engine::AstGrep,
        why: "ast-grep not found on PATH".to_string(),
    }
}

fn ok(before: RuleOutcome, head: RuleOutcome) -> Setup {
    Setup { make_fails: false, commit_fails: false, top_fails: false, before: Some(before), head, cause: None }
}

fn run(setup: Setup, failing: bool) -> (CaseVerdict, Vec<String>, String) {
    let log = RefCell::new(Vec::new());
    let runs = Cell::new(0);
    let step = |text: String| log.borrow_mut().push(text);
    let make_folder = || {
        step("make".to_string());
        if setup.make_fails {
            return Err(io::Error::other("no space"));
        }
        Ok(PathBuf::from("/case"))
    };
    let write_file = |path: &Path, text: &str| {
        step(format!("write {} {text:?}", path.display()));
        Ok(())
    };
    let commit_all = |folder: &Path| {
        step(format!("commit {}", folder.display()));
        if setup.commit_fails {
            return Err(io::Error::other("no git"));
        }
        Ok("b45e".to_string())
    };
    let run_rules = |rf: &RuleFile, repo: &Path, only: &[RelPath], base: Option<&str>| {
        let ids: Vec<&str> = rf.rules.iter().map(|rule| rule.id.as_str()).collect();
        step(format!("run {} {} {ids:?} {} {base:?}", rf.folder.display(), repo.display(), only.len()));
        runs.set(runs.get() + 1);
        let (id, outcome) = match (runs.get(), &setup.before) {
            (1, Some(before)) => ("tm-sleep", before.clone()),
            (1, None) => ("tm-other", found(&[])),
            _ => ("tm-sleep", setup.head.clone()),
        };
        let run = RuleRun::new(id.to_string(), Engine::AstGrep, outcome, None);
        let run = match setup.cause {
            Some(cause) => run.with_cause(cause),
            None => run,
        };
        CheckedRules { runs: vec![run], engines: vec![] }
    };
    let repo = ports_fakes::FakeRepo::new();
    let repo = if setup.top_fails {
        repo
    } else {
        repo.with_copy(PathBuf::from("/case"), ports::Oid("b45e".into()), vec![], vec![], vec![], vec![])
    };
    let files = ports_fakes::FakeFiles::new();
    let world = BaselineWorld {
        repo: &repo,
        files: &files,
        report_ports: &report::ReportPorts { repo: &repo, files: &files, clock: &ports_fakes::FakeClock::new(0) },
        default_sets: &[],
        rules_of: &|_| unreachable!("rules_of"),
        make_folder: &make_folder,
        write_file: &write_file,
        commit_all: &commit_all,
        remove_folder: &|folder| {
            step(format!("remove {}", folder.display()));
            Ok(())
        },
        run_rules: &run_rules,
    };
    let mut rule = Rule::new("tm-sleep", Engine::AstGrep, "sleep.yml");
    rule.only_with_base = true;
    let cases = RuleCases {
        failing: vec![CaseFile { path: "a.py".to_string(), text: "x = 1\nsleep(1)\n" }],
        passing: vec![CaseFile { path: "a.py".to_string(), text: "x = 1\n" }],
        expected: ExpectedFinding { rule_id: "tm-sleep".to_string(), path: "a.py".to_string(), line: 2 },
    };
    let mut err = Vec::new();
    let verdict = run_change_case(&rule, failing, &cases, &world, &mut err);
    let steps = log.borrow().clone();
    (verdict, steps, String::from_utf8(err).unwrap())
}

#[test]
fn run_change_case_rows() {
    let ran = |steps: &[&str]| steps.iter().map(|step| step.to_string()).collect::<Vec<_>>();
    let broken = |why: &str| CaseVerdict::Broken { why: why.to_string() };
    let a = Path::new("/case").join("a.py");
    let base = &format!("write {} \"x = 1\\n\"", a.display());
    let change = &format!("write {} \"x = 1\\nsleep(1)\\n\"", a.display());
    let ruled = "run /case /case [\"tm-sleep\"] 0 Some(\"b45e\")";
    let not_an_id = "the case's base \"b45e\" is not a commit id";
    let rows = [
        (
            "failing: the base holds the passing files, run before the failing files are written and again after",
            ok(found(&[]), found(&[2])),
            true,
            broken(not_an_id),
            ran(&["make", base, "commit /case", ruled, change, ruled, "remove /case"]),
        ),
        (
            "passing: the base is the empty folder, run before the passing files are written and again after",
            ok(found(&[]), found(&[])),
            false,
            broken(not_an_id),
            ran(&["make", "commit /case", ruled, base, ruled, "remove /case"]),
        ),
        (
            "a run on the base that failed is broken, and the change is not written",
            ok(
                RuleOutcome::Failed {
                    rule: "tm-sleep".to_string(),
                    engine: Engine::AstGrep,
                    code: Some(2),
                    stderr: "bad pattern\n".to_string(),
                    errors: Vec::new(),
                },
                found(&[2]),
            ),
            true,
            broken("the rule failed on the case's base: bad pattern"),
            ran(&["make", base, "commit /case", ruled, "remove /case"]),
        ),
        (
            "a run on the base that is not available is broken",
            ok(absent(), absent()),
            false,
            broken("the rule is not available on the case's base: ast-grep not found on PATH"),
            ran(&["make", "commit /case", ruled, "remove /case"]),
        ),
        (
            "a base run that holds no run of the rule",
            Setup { before: None, ..ok(found(&[]), found(&[2])) },
            true,
            broken("the rule was not run"),
            ran(&["make", base, "commit /case", ruled, "remove /case"]),
        ),
        (
            "a failed run after the change is judged with its exit code and stderr",
            ok(
                found(&[]),
                RuleOutcome::Failed {
                    rule: "tm-sleep".to_string(),
                    engine: Engine::AstGrep,
                    code: Some(2),
                    stderr: "bad pattern\n".to_string(),
                    errors: Vec::new(),
                },
            ),
            true,
            broken("the rule failed, exit 2: bad pattern"),
            ran(&["make", base, "commit /case", ruled, change, ruled, "remove /case"]),
        ),
        (
            "a run after the change with no findings is judged as it is, with the run's cause",
            Setup { cause: Some(NotAvailableCause::EngineNotOnPath), ..ok(found(&[]), absent()) },
            true,
            CaseVerdict::NotAvailable {
                why: "ast-grep not found on PATH".to_string(),
                cause: Some(NotAvailableCause::EngineNotOnPath),
            },
            ran(&["make", base, "commit /case", ruled, change, ruled, "remove /case"]),
        ),
        (
            "missing repository top",
            Setup { top_fails: true, ..ok(found(&[]), found(&[2])) },
            true,
            broken("cannot find the case's repository top: not a working copy"),
            ran(&["make", base, "commit /case", ruled, change, ruled, "remove /case"]),
        ),
        (
            "a base that cannot be committed runs nothing",
            Setup { commit_fails: true, ..ok(found(&[]), found(&[])) },
            true,
            broken("cannot commit the case's base: no git"),
            ran(&["make", base, "commit /case", "remove /case"]),
        ),
        (
            "a folder that cannot be made runs and removes nothing",
            Setup { make_fails: true, ..ok(found(&[]), found(&[])) },
            true,
            broken("cannot make the case folder: no space"),
            ran(&["make"]),
        ),
    ];
    for (name, setup, failing, want, want_steps) in rows {
        let (verdict, steps, err) = run(setup, failing);
        assert_eq!(verdict, want, "{name}");
        assert_eq!(steps, want_steps, "{name}");
        assert_eq!(err, "", "{name}");
    }
}
