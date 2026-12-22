// codechi:test zit
use cli::{run_baseline_test, BaselineArgs, BaselineWorld};
use engines::{CheckedRules, RuleRun};
use rules::{CaseFile, Engine, ExpectedFinding, Finding, Kind, RelPath, Rule, RuleCases, RuleOutcome, Severity};
use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};

struct TempFolder(PathBuf);

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(windows)]
fn short_form(folder: &Path) -> Option<PathBuf> {
    use std::os::windows::process::CommandExt;

    let output = std::process::Command::new("cmd")
        .raw_arg("/d /c for %I in (.) do @echo %~fsI")
        .current_dir(folder)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = std::str::from_utf8(&output.stdout).ok()?.trim();
    let path = PathBuf::from(text);
    if path.file_name() == folder.file_name() {
        None
    } else {
        Some(path)
    }
}

#[test]
fn run_baseline_test_keeps_caused_through_the_repository_top() {
    #[allow(unused_mut)]
    let mut forms: Vec<(&str, fn(&Path) -> Option<PathBuf>)> = vec![("long", |folder| Some(folder.to_path_buf()))];
    #[cfg(windows)]
    forms.push(("8.3 short", short_form));

    let mut failures = Vec::new();
    for (name, form) in forms {
        let real = BaselineWorld::real();
        let probe = TempFolder((real.make_folder)().unwrap());
        let available = form(&probe.0).is_some();
        (real.remove_folder)(&probe.0).unwrap();
        if !available {
            eprintln!("skipped the {name} row: the case folder {} has no 8.3 short name on this volume", probe.0.display());
            continue;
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
        let folders = RefCell::new(Vec::new());
        let top_failures = RefCell::new(Vec::new());
        let make_folder = || {
            let made = (real.make_folder)()?;
            folders.borrow_mut().push(TempFolder(made.clone()));
            let path = form(&made).ok_or_else(|| std::io::Error::other("case folder has no requested form"))?;
            match real.repo.top(&path) {
                Ok(top) => match (fs::canonicalize(&top), fs::canonicalize(&made)) {
                    (Ok(actual), Ok(expected)) if actual == expected => {}
                    result => top_failures.borrow_mut().push(format!("{name}: repository top {} differs from {}: {result:?}", top.display(), made.display())),
                },
                Err(error) => top_failures.borrow_mut().push(format!("{name}: repository top failed: {error:?}")),
            }
            Ok(path)
        };
        let runs = Cell::new(0);
        let run_rules = |_: &rules::RuleFile, folder: &Path, _: &[RelPath], _: Option<&str>| {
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
        let world = BaselineWorld { make_folder: &make_folder, rules_of: &rules_of, run_rules: &run_rules, ..real };
        let args = BaselineArgs { set: Some("test@1".into()), json: false };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = run_baseline_test(&args, &world, &mut out, &mut err);
        let stdout = String::from_utf8_lossy(&out);
        let stderr = String::from_utf8_lossy(&err);
        let folders = folders.borrow();
        failures.extend(top_failures.into_inner());
        if exit != 0 || !stdout.lines().any(|line| line == "test@1 tm-change-adds-sleep (ast-grep): holds") || runs.get() != 4 || folders.len() != 2 {
            failures.push(format!("{name}: exit {exit}, runs {}, folders {}, stdout {stdout}, stderr {stderr}", runs.get(), folders.len()));
        }
        for folder in folders.iter() {
            if folder.0.exists() {
                failures.push(format!("{name}: case folder remains: {}", folder.0.display()));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
