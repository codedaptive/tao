// codechi:test zit
use super::{home::Home, run_case_tests::cases};
use crate::app::{run_change_case::run_change_case, BaselineWorld};
use crate::output::CaseVerdict;
use engines::{CheckedRules, RuleRun};
use rules::{Engine, Rule, RuleOutcome};
use std::{cell::Cell, io};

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
            ..BaselineWorld::real()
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
