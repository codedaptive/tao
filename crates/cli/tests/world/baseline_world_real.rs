// codechi:test zit

use crate::real_ports::real_ports;
use crate::real_report_ports::real_report_ports;
use cli::{run_baseline_test, BaselineArgs, BaselineWorld};
use engines::{CheckedRules, RuleRun};
use rules::{CaseFile, Engine, ExpectedFinding, Finding, Kind, RelPath, Rule, RuleCases, RuleOutcome, Severity};
use std::cell::{Cell, RefCell};
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

#[test]
fn real_comments_rules_run_both_cases() {
    let mut failures = Vec::new();
    let rules = rules::baseline_rules("comments@1").unwrap();
    assert!(!rules.is_empty());
    for rule in rules {
        assert!(rule.only_with_base, "{} is not a change rule", rule.id);
        let expected = &rule.cases().unwrap().expected;
        let runs = Cell::new(0);
        let rules_of = |_: &str| Ok(vec![rule.clone()]);
        let run_rules = |rf: &rules::RuleFile, _: &std::path::Path, _: &[RelPath], _: Option<&str>| {
            runs.set(runs.get() + 1);
            let rule = &rf.rules[0];
            let findings = if runs.get() == 2 {
                vec![Finding::new(
                    &expected.rule_id, (rule.engine, rule.kind, rule.severity), RelPath::new(&expected.path),
                    u32::try_from(expected.line).unwrap(), None, "finding", "fix it",
                )]
            } else {
                Vec::new()
            };
            CheckedRules {
                runs: vec![RuleRun::new(rule.id.clone(), rule.engine, RuleOutcome::Findings(findings), None)],
                engines: vec![],
            }
        };
        let world = BaselineWorld { rules_of: &rules_of, run_rules: &run_rules, ..BaselineWorld::real(real_ports(), real_report_ports()) };
        let args = BaselineArgs { set: Some("comments@1".into()), json: false };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = run_baseline_test(&args, &world, &mut out, &mut err);
        let out = String::from_utf8(out).unwrap();
        let expected_line = format!("comments@1 {} (ast-grep): holds", rule.id);
        if exit != 0 || !out.lines().any(|line| line == expected_line) || runs.get() != 4 {
            failures.push(format!("{}: exit {exit}, runs {}, stdout {out}, stderr {}", rule.id, runs.get(), String::from_utf8_lossy(&err)));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

static NEXT: AtomicU64 = AtomicU64::new(0);

struct TempFolder(PathBuf);

impl TempFolder {
    fn new() -> Self {
        loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("cctao-cli-baseline-test-{}-{n}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("cannot make {}: {e}", path.display()),
            }
        }
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn test_rule(failing_path: &str) -> Rule {
    let mut rule = Rule::new("tm-zeta", Engine::Ruff, "F401");
    rule.embedded_cases = Some(RuleCases {
        failing: vec![CaseFile { path: failing_path.into(), text: "import os\n" }],
        passing: vec![CaseFile { path: "pkg/a.py".into(), text: "print(1)\n" }],
        expected: ExpectedFinding { rule_id: "tm-zeta".into(), path: "pkg/a.py".into(), line: 1 },
    });
    rule
}

#[test]
fn make_folder_creates_distinct_empty_git_folders() {
    let world = BaselineWorld::real(real_ports(), real_report_ports());
    let first = (world.make_folder)().unwrap();
    let _first_holder = TempFolder(first.parent().unwrap().to_path_buf());
    let second = (world.make_folder)().unwrap();
    let _second_holder = TempFolder(second.parent().unwrap().to_path_buf());
    assert_ne!(first, second);
    for folder in [&first, &second] {
        assert_eq!(folder.parent().and_then(|holder| holder.parent()), Some(std::env::temp_dir().as_path()));
        assert!(folder.is_dir());
        assert!(folder.join(".git").is_dir());
        let entries: Vec<_> = fs::read_dir(folder).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(entries, vec![std::ffi::OsString::from(".git")]);
    }
}

#[test]
fn write_file_creates_parents_and_writes_text() {
    let world = BaselineWorld::real(real_ports(), real_report_ports());
    let folder = TempFolder::new();
    let file = folder.0.join("src/deep/a.py");
    (world.write_file)(&file, "import os\n").unwrap();
    assert_eq!(fs::read_to_string(file).unwrap(), "import os\n");
}

#[test]
fn remove_folder_takes_only_a_baseline_holder() {
    let world = BaselineWorld::real(real_ports(), real_report_ports());
    let made = (world.make_folder)().unwrap();
    let _made_holder = TempFolder(made.parent().unwrap().to_path_buf());
    let root = TempFolder::new();
    let plain = root.0.join("plain").join("case");
    let occupied = root.0.join("cctao-baseline-occupied").join("case");
    fs::create_dir_all(&plain).unwrap();
    fs::write(plain.join("a.py"), "text").unwrap();
    fs::create_dir_all(&occupied).unwrap();
    fs::write(occupied.parent().unwrap().join("other"), "text").unwrap();
    let rows = [
        ("made holder", made, (true, false, false, false)),
        ("plain parent", plain, (true, false, true, false)),
        ("occupied holder", occupied, (false, false, true, true)),
    ];
    let mut failures = Vec::new();
    for (name, case, expected) in rows {
        let holder = case.parent().unwrap();
        let result = (world.remove_folder)(&case);
        let actual = (result.is_ok(), case.exists(), holder.exists(), holder.join("other").exists());
        if actual != expected {
            failures.push(format!("{name}: {actual:?}, expected {expected:?}, result {result:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn rules_of_resolves_and_rejects_sets() {
    let world = BaselineWorld::real(real_ports(), real_report_ports());
    assert!((world.rules_of)("standard@1").is_ok());
    assert_eq!((world.rules_of)("nosuch@1").unwrap_err()[0].what, "unknown baseline set \"nosuch\"");
}

fn run_with_real_sets(set: Option<&str>) -> (u8, String, String, Vec<String>) {
    let real = BaselineWorld::real(real_ports(), real_report_ports());
    let read = RefCell::new(Vec::new());
    let rules_of = |set: &str| {
        read.borrow_mut().push(set.to_string());
        (real.rules_of)(set)
    };
    let on_base = Cell::new(false);
    let run_rules = |rf: &rules::RuleFile, _: &std::path::Path, _: &[RelPath], _: Option<&str>| {
        let rule = &rf.rules[0];
        on_base.set(rule.only_with_base && !on_base.get());
        let outcome = if on_base.get() {
            RuleOutcome::Findings(Vec::new())
        } else {
            RuleOutcome::NotAvailable { rule: rule.id.clone(), engine: rule.engine, why: "engine unavailable".to_string() }
        };
        CheckedRules { runs: vec![RuleRun::new(rule.id.clone(), rule.engine, outcome, None)], engines: vec![] }
    };
    let world = BaselineWorld {
        rules_of: &rules_of,
        repo: &ports_fakes::FakeRepo::new(),
        files: &ports_fakes::FakeFiles::new(),
        make_folder: &|| Ok(PathBuf::from("/nonexistent-cctao-baseline-case")),
        write_file: &|_, _| Ok(()),
        commit_all: &|_| Ok("base".to_string()),
        remove_folder: &|_| Ok(()),
        run_rules: &run_rules,
        ..real
    };
    let args = BaselineArgs { set: set.map(str::to_string), json: false };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit = run_baseline_test(&args, &world, &mut out, &mut err);
    (exit, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap(), read.into_inner())
}

/// RIT: the house set prints every real rule in order, with the total and no held or broken rules.
#[test]
fn real_sets_house_runs() {
    let (exit, out, err, _) = run_with_real_sets(Some("house@1"));
    assert_eq!(exit, 3, "stderr: {err}");
    assert_eq!(err, "");
    let expected: Vec<_> = rules::baseline_rules("house@1").unwrap().into_iter().map(|rule| rule.id).collect();
    let printed: Vec<_> = out.lines().filter(|line| !line.starts_with(' ') && line.contains(" ("))
        .map(|line| {
            let (set, rest) = line.split_once(' ').unwrap();
            assert_eq!(set, "house@1");
            rest.split_once(" (").unwrap().0
        }).collect();
    assert_eq!(printed, expected);
    let counts = out.lines().find(|line| line.contains(" rules: ")).unwrap();
    assert!(counts.starts_with(&format!("{} rules:", expected.len())), "{counts}");
    assert!(counts.contains(": 0 hold, 0 broken,"), "{counts}");
}

#[test]
fn real_house_required_params_run_both_cases() {
    let target = "tm-house-unit-test-fakes-own-kit-python";
    let rule = rules::baseline_rules("house@1").unwrap().into_iter().find(|rule| rule.id == target).unwrap();
    assert!(rule.only_with_base, "{target} is a change rule");
    let expected = &rule.cases().unwrap().expected;
    let line = u32::try_from(expected.line).unwrap();
    let rules_of = |set: &str| {
        assert_eq!(set, "house@1");
        Ok(vec![rule.clone()])
    };
    let seen = RefCell::new(Vec::new());
    let run_rules = |rf: &rules::RuleFile, _: &std::path::Path, _: &[RelPath], _: Option<&str>| {
        let rule = &rf.rules[0];
        let mut seen = seen.borrow_mut();
        seen.push(rule.params.clone());
        let findings = if seen.len() == 2 {
            vec![Finding::new(
                &expected.rule_id, (rule.engine, rule.kind, rule.severity), RelPath::new(&expected.path),
                line, None, "fake finding", "fix it",
            )]
        } else {
            Vec::new()
        };
        let outcome = RuleOutcome::Findings(findings);
        CheckedRules { runs: vec![RuleRun::new(rule.id.clone(), rule.engine, outcome, None)], engines: vec![] }
    };
    let world = BaselineWorld { rules_of: &rules_of, run_rules: &run_rules, ..BaselineWorld::real(real_ports(), real_report_ports()) };
    let args = BaselineArgs { set: Some("house@1".into()), json: false };
    let mut out = Vec::new();
    run_baseline_test(&args, &world, &mut out, &mut Vec::new());
    let out = String::from_utf8(out).unwrap();
    assert!(out.lines().any(|line| line == "house@1 tm-house-unit-test-fakes-own-kit-python (ast-grep): holds"), "{out}");
    let seen = seen.borrow();
    assert_eq!(seen.len(), 4);
    for params in seen.iter() {
        assert_eq!(params.get("own_package"), Some(&toml::Value::Array(vec!["ledger".into()])));
    }
}

/// RIT: without a named set, the real world reads exactly the sets `rules::baseline_sets` marks ready, in its order.
/// Which sets are ready is rules' data, so the expected list comes from there, and it must not be empty.
#[test]
fn real_sets_default_reads_ready_only() {
    let ready: Vec<String> =
        rules::baseline_sets().into_iter().filter(|(_, ready)| *ready).map(|(set, _)| set).collect();
    assert!(!ready.is_empty(), "rules marks no baseline set ready");
    let (_, _, _, read) = run_with_real_sets(None);
    assert_eq!(read, ready);
}

#[test]
fn run_baseline_test_writes_cases_and_removes_folders() {
    let rule = test_rule("pkg/a.py");
    let rules_of = |set: &str| {
        assert_eq!(set, "test@1");
        Ok(vec![rule.clone()])
    };
    let seen = RefCell::new(Vec::new());
    let run_rules = |_: &rules::RuleFile, folder: &std::path::Path, _: &[RelPath], _: Option<&str>| {
        let folder = TempFolder(folder.to_path_buf());
        let text = fs::read_to_string(folder.0.join("pkg/a.py")).unwrap();
        let findings = if text == "import os\n" {
            vec![Finding::new(
                "tm-zeta", (Engine::Ruff, Kind::Quality, Severity::Error), RelPath::new("pkg/a.py"),
                1_u32, None, "unused import", "remove it",
            )]
        } else {
            Vec::new()
        };
        seen.borrow_mut().push((folder, text));
        CheckedRules {
            runs: vec![RuleRun::new("tm-zeta".into(), Engine::Ruff, RuleOutcome::Findings(findings), None)],
            engines: Vec::new(),
        }
    };
    let world = BaselineWorld { rules_of: &rules_of, run_rules: &run_rules, ..BaselineWorld::real(real_ports(), real_report_ports()) };
    let args = BaselineArgs { set: Some("test@1".into()), json: false };
    assert_eq!(run_baseline_test(&args, &world, &mut Vec::new(), &mut Vec::new()), 0);
    let seen = seen.borrow();
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0].1, "import os\n");
    assert_eq!(seen[1].1, "print(1)\n");
    assert_ne!(seen[0].0.0, seen[1].0.0);
    for (folder, _) in seen.iter() {
        assert!(!folder.0.exists(), "case folder remains: {}", folder.0.display());
    }
}

#[test]
fn run_baseline_test_rejects_escape_and_removes_folder() {
    let parent = TempFolder::new();
    let real = BaselineWorld::real(real_ports(), real_report_ports());
    let made = RefCell::new(Vec::new());
    let make_folder = || {
        let original = (real.make_folder)()?;
        let holder = TempFolder(original.parent().unwrap().to_path_buf());
        let folder = parent.0.join(holder.0.file_name().unwrap());
        fs::rename(&original, &folder)?;
        made.borrow_mut().push(folder.clone());
        Ok(folder)
    };
    let rule = test_rule("../escape.py");
    let rules_of = |set: &str| {
        assert_eq!(set, "test@1");
        Ok(vec![rule.clone()])
    };
    let run_rules = |_: &rules::RuleFile, _: &std::path::Path, _: &[RelPath], _: Option<&str>| CheckedRules {
        runs: vec![RuleRun::new("tm-zeta".into(), Engine::Ruff, RuleOutcome::Findings(Vec::new()), None)],
        engines: Vec::new(),
    };
    let world = BaselineWorld { make_folder: &make_folder, rules_of: &rules_of, run_rules: &run_rules, ..real };
    let args = BaselineArgs { set: Some("test@1".into()), json: false };
    assert_eq!(run_baseline_test(&args, &world, &mut Vec::new(), &mut Vec::new()), 1);
    let made = made.borrow();
    assert_eq!(made.len(), 2);
    for folder in made.iter() {
        assert!(!folder.exists(), "case folder remains: {}", folder.display());
    }
    assert!(!parent.0.join("escape.py").exists());
}

#[test]
fn run_baseline_test_keeps_only_findings_the_change_brings() {
    let mut rule = Rule::new("tm-change-adds-sleep", Engine::AstGrep, "sleep.yml");
    rule.only_with_base = true;
    rule.embedded_cases = Some(RuleCases {
        failing: vec![CaseFile { path: "a.py".into(), text: "x = 1\nsleep(1)\n" }],
        passing: vec![CaseFile { path: "a.py".into(), text: "x = 1\n" }],
        expected: ExpectedFinding { rule_id: "tm-change-adds-sleep".into(), path: "a.py".into(), line: 2 },
    });
    let rules_of = |set: &str| {
        assert_eq!(set, "test@1");
        Ok(vec![rule.clone()])
    };
    let real = BaselineWorld::real(real_ports(), real_report_ports());
    let folders = RefCell::new(Vec::new());
    let make_folder = || {
        let folder = (real.make_folder)()?;
        folders.borrow_mut().push(TempFolder(folder.parent().unwrap().to_path_buf()));
        Ok(folder)
    };
    let texts = RefCell::new(Vec::new());
    let run_rules = |_: &rules::RuleFile, folder: &std::path::Path, _: &[RelPath], _: Option<&str>| {
        let place = (Engine::AstGrep, Kind::Quality, Severity::Error);
        let text = fs::read_to_string(folder.join("a.py")).ok();
        let mut findings =
            vec![Finding::new("tm-change-adds-sleep", place, RelPath::new("pyproject.toml"), None::<u32>, None, "project", "f")];
        if let Some(text) = &text {
            for (n, _) in text.lines().enumerate().filter(|(_, line)| line.contains("sleep")) {
                let line = u32::try_from(n + 1).unwrap();
                findings.push(Finding::new("tm-change-adds-sleep", place, RelPath::new("a.py"), line, None, "sleep", "f"));
            }
        }
        texts.borrow_mut().push(text);
        CheckedRules {
            runs: vec![RuleRun::new("tm-change-adds-sleep".into(), Engine::AstGrep, RuleOutcome::Findings(findings), None)],
            engines: Vec::new(),
        }
    };
    let world = BaselineWorld { make_folder: &make_folder, rules_of: &rules_of, run_rules: &run_rules, ..real };
    let args = BaselineArgs { set: Some("test@1".into()), json: false };
    let mut out = Vec::new();
    let exit = run_baseline_test(&args, &world, &mut out, &mut Vec::new());
    let folders = folders.borrow();
    assert_eq!(folders.len(), 2);
    for folder in folders.iter() {
        assert!(!folder.0.exists(), "case folder remains: {}", folder.0.display());
    }
    let base = Some("x = 1\n".to_string());
    let change = Some("x = 1\nsleep(1)\n".to_string());
    assert_eq!(*texts.borrow(), vec![base.clone(), change, None, base]);
    assert_eq!(exit, 0, "output: {}", String::from_utf8_lossy(&out));
    assert!(String::from_utf8(out).unwrap().lines().any(|line| {
        line == "test@1 tm-change-adds-sleep (ast-grep): holds"
    }));
}

#[cfg(unix)]
#[test]
fn run_baseline_test_keeps_caused_through_a_linked_case_folder() {
    struct Link(PathBuf);
    impl Drop for Link {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }

    let mut rule = Rule::new("tm-change-adds-sleep", Engine::AstGrep, "sleep.yml");
    rule.only_with_base = true;
    rule.embedded_cases = Some(RuleCases {
        failing: vec![CaseFile { path: "a.py".into(), text: "sleep(0)\nx = 1\nsleep(1)\n" }],
        passing: vec![CaseFile { path: "a.py".into(), text: "sleep(0)\nx = 1\n" }],
        expected: ExpectedFinding { rule_id: "tm-change-adds-sleep".into(), path: "a.py".into(), line: 3 },
    });
    let rules_of = |set: &str| {
        assert_eq!(set, "test@1");
        Ok(vec![rule.clone()])
    };
    let real = BaselineWorld::real(real_ports(), real_report_ports());
    let folders = RefCell::new(Vec::new());
    let make_folder = || {
        let folder = (real.make_folder)()?;
        let holder = TempFolder(folder.parent().unwrap().to_path_buf());
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let link = std::env::temp_dir().join(format!("cctao-cli-link-{}-{n}", std::process::id()));
        std::os::unix::fs::symlink(&folder, &link)?;
        folders.borrow_mut().push((Link(link.clone()), holder));
        Ok(link)
    };
    let remove_folder = |link: &std::path::Path| {
        let case = fs::read_link(link)?;
        (real.remove_folder)(&case)?;
        fs::remove_file(link)
    };
    let runs = Cell::new(0);
    let run_rules = |_: &rules::RuleFile, folder: &std::path::Path, _: &[RelPath], _: Option<&str>| {
        runs.set(runs.get() + 1);
        let mut findings = Vec::new();
        if runs.get() <= 2 {
            for (n, _) in fs::read_to_string(folder.join("a.py")).unwrap().lines().enumerate()
                .filter(|(_, line)| line.contains("sleep"))
            {
                findings.push(Finding::new(
                    "tm-change-adds-sleep", (Engine::AstGrep, Kind::Quality, Severity::Error),
                    RelPath::new("a.py"), u32::try_from(n + 1).unwrap(), None, "sleep", "f",
                ));
            }
        }
        CheckedRules {
            runs: vec![RuleRun::new("tm-change-adds-sleep".into(), Engine::AstGrep, RuleOutcome::Findings(findings), None)],
            engines: Vec::new(),
        }
    };
    let world = BaselineWorld { make_folder: &make_folder, remove_folder: &remove_folder, rules_of: &rules_of, run_rules: &run_rules, ..real };
    let args = BaselineArgs { set: Some("test@1".into()), json: false };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit = run_baseline_test(&args, &world, &mut out, &mut err);
    assert_eq!(exit, 0, "stdout: {}\nstderr: {}", String::from_utf8_lossy(&out), String::from_utf8_lossy(&err));
    assert!(String::from_utf8_lossy(&out).lines().any(|line| line == "test@1 tm-change-adds-sleep (ast-grep): holds"));
    assert_eq!(runs.get(), 4);
    let folders = folders.borrow();
    assert_eq!(folders.len(), 2);
    for (link, folder) in folders.iter() {
        assert_eq!(fs::symlink_metadata(&link.0).unwrap_err().kind(), ErrorKind::NotFound);
        assert!(!folder.0.exists(), "case folder remains: {}", folder.0.display());
    }
}

#[test]
fn run_baseline_test_keeps_new_no_line_findings_on_added_files() {
    let mut failures = Vec::new();
    for (path, text) in [("empty.txt", ""), ("binary.dat", "\0bin\n")] {
        let mut rule = Rule::new("tm-change-file", Engine::AstGrep, "file.yml");
        rule.only_with_base = true;
        rule.embedded_cases = Some(RuleCases {
            failing: vec![CaseFile { path: path.into(), text }],
            passing: vec![CaseFile { path: "other.txt".into(), text: "other\n" }],
            expected: ExpectedFinding { rule_id: "tm-change-file".into(), path: path.into(), line: 1 },
        });
        let rules_of = |_: &str| Ok(vec![rule.clone()]);
        let real = BaselineWorld::real(real_ports(), real_report_ports());
        let folders = RefCell::new(Vec::new());
        let make_folder = || {
            let folder = (real.make_folder)()?;
            folders.borrow_mut().push(TempFolder(folder.parent().unwrap().to_path_buf()));
            Ok(folder)
        };
        let run_rules = |_: &rules::RuleFile, folder: &std::path::Path, _: &[RelPath], _: Option<&str>| {
            let findings = if folder.join(path).exists() {
                vec![Finding::new(
                    "tm-change-file", (Engine::AstGrep, Kind::Quality, Severity::Error),
                    RelPath::new(path), None::<u32>, None, "finding", "fix it",
                )]
            } else {
                Vec::new()
            };
            CheckedRules {
                runs: vec![RuleRun::new("tm-change-file".into(), Engine::AstGrep, RuleOutcome::Findings(findings), None)],
                engines: Vec::new(),
            }
        };
        let world = BaselineWorld { make_folder: &make_folder, rules_of: &rules_of, run_rules: &run_rules, ..real };
        let args = BaselineArgs { set: Some("test@1".into()), json: false };
        let mut out = Vec::new();
        run_baseline_test(&args, &world, &mut out, &mut Vec::new());
        let folders = folders.borrow();
        assert_eq!(folders.len(), 2, "{path}");
        for folder in folders.iter() {
            assert!(!folder.0.exists(), "case folder remains: {}", folder.0.display());
        }
        let out = String::from_utf8(out).unwrap();
        if !out.lines().any(|line| line.contains(&format!("gave tm-change-file at {path}"))) {
            failures.push(format!("{path}: {out}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
