// codechi:test zut
use super::rule_counts::rule_counts;
use crate::RuleCount;
use engines::RuleRun;
use rules::{Engine, RuleFile, RuleOutcome};
use std::path::Path;
use std::collections::HashSet;
use std::cell::Cell;

const NO_RULES: &str = "version = 1\n";
const ERROR_AND_WATCH: &str = "version = 1\n\
[[rule]]\nid = \"e\"\nengine = \"clippy\"\ncheck = \"clippy::all\"\nfix = \"Fix lint.\"\n\
[[rule]]\nid = \"w\"\nengine = \"ruff\"\ncheck = \"F841\"\nseverity = \"watch\"\nfix = \"Remove variable.\"\n";
const WATCH_FIRST: &str = "version = 1\n\
[[rule]]\nid = \"w\"\nengine = \"ruff\"\ncheck = \"F841\"\nseverity = \"watch\"\nfix = \"Remove variable.\"\n\
[[rule]]\nid = \"e\"\nengine = \"ruff\"\ncheck = \"F401\"\nfix = \"Remove import.\"\n";
const WATCH_ONLY: &str = "version = 1\n\
[[rule]]\nid = \"w\"\nengine = \"ruff\"\ncheck = \"F841\"\nseverity = \"watch\"\nfix = \"Remove variable.\"\n\
[[rule]]\nid = \"v\"\nengine = \"ruff\"\ncheck = \"F401\"\nseverity = \"watch\"\nfix = \"Remove import.\"\n";

fn run(id: &str, engine: Engine, chars: Option<usize>) -> RuleRun {
    RuleRun::new(id.into(), engine, RuleOutcome::Findings(vec![]), chars)
}

fn count(rule: &str, engine: &str, chars: u64, ran: bool) -> RuleCount {
    RuleCount { rule: rule.into(), engine: engine.into(), chars, ran }
}

#[test]
fn counts_each_run_in_order_except_a_watch_rules() {
    let rows = [
        (
            "order, engine names, absent and empty runs",
            NO_RULES,
            true, Some("test-session"),
            vec![run("missing", Engine::Ruff, None), run("empty", Engine::AstGrep, Some(0)), run("output", Engine::Ruff, Some(123))],
            vec![count("missing", "ruff", 0, false), count("empty", "ast-grep", 0, true), count("output", "ruff", 123, true)],
        ),
        (
            "a watch rule's run has no count",
            ERROR_AND_WATCH,
            true, Some("test-session"),
            vec![run("e", Engine::Clippy, Some(40)), run("w", Engine::Ruff, Some(90))],
            vec![count("e", "clippy", 40, true)],
        ),
        (
            "shared run with a watch rule first",
            WATCH_FIRST,
            true, Some("test-session"),
            vec![run("w", Engine::Ruff, None), run("e", Engine::Ruff, Some(90))],
            vec![count("e", "ruff", 90, true)],
        ),
        (
            "shared run of watch rules only",
            WATCH_ONLY,
            true, Some("test-session"),
            vec![run("w", Engine::Ruff, None), run("v", Engine::Ruff, None)],
            vec![],
        ),
        (
            "no session counts every run with characters",
            NO_RULES,
            true, None,
            vec![run("missing", Engine::Ruff, None), run("empty", Engine::AstGrep, Some(0)), run("output", Engine::Ruff, Some(123))],
            vec![count("missing", "ruff", 0, false), count("empty", "ast-grep", 0, true), count("output", "ruff", 123, true)],
        ),
        (
            "no session still leaves watch rules out",
            ERROR_AND_WATCH,
            true, None,
            vec![run("e", Engine::Clippy, Some(40)), run("w", Engine::Ruff, Some(90))],
            vec![count("e", "clippy", 40, true)],
        ),
        (
            "recording off counts nothing, even in a session",
            NO_RULES,
            false, Some("test-session"),
            vec![run("missing", Engine::Ruff, None), run("empty", Engine::AstGrep, Some(0)), run("output", Engine::Ruff, Some(123))],
            vec![count("missing", "ruff", 0, false), count("empty", "ast-grep", 0, false), count("output", "ruff", 0, false)],
        ),
        (
            "recording off with no session counts nothing and leaves watch rules out",
            ERROR_AND_WATCH,
            false, None,
            vec![run("e", Engine::Clippy, Some(40)), run("w", Engine::Ruff, Some(90))],
            vec![count("e", "clippy", 0, false)],
        ),
    ];
    for (name, text, recording, session, runs, want) in rows {
        let rf = RuleFile::parse(text, Path::new("/repo")).unwrap();
        let seen = HashSet::new();
        let got = rule_counts(&runs, &rf, recording, session.map(|_| &seen), &|run| {
            assert!(recording && session.is_some(), "{name}: key called without a recorded session");
            assert!(run.raw_chars.is_some(), "key called for absent run");
            assert_ne!(run.rule, "w", "watch rule keyed");
            None
        });
        assert_eq!(got, (want, vec![]), "{name}");
    }
    let rf = RuleFile::parse(ERROR_AND_WATCH, Path::new("/repo")).unwrap();
    for (name, seen, inputs, expected, returned, calls) in [
        ("seen", vec!["k"], vec![("e", Some(40), Some("k"))], vec![count("e", "ruff", 0, false)], vec![], 1),
        ("new", vec![], vec![("e", Some(40), Some("k"))], vec![count("e", "ruff", 40, true)], vec!["k"], 1),
        ("duplicate", vec![], vec![("e", Some(40), Some("k")), ("e", Some(80), Some("k"))], vec![count("e", "ruff", 40, true), count("e", "ruff", 0, false)], vec!["k"], 2),
        ("unkeyable", vec![], vec![("e", Some(40), None)], vec![count("e", "ruff", 40, true)], vec![], 1),
        ("absent and watch", vec![], vec![("e", None, Some("k")), ("w", Some(40), Some("k"))], vec![count("e", "ruff", 0, false)], vec![], 0),
    ] {
        let seen: HashSet<String> = seen.into_iter().map(str::to_string).collect();
        let runs: Vec<_> = inputs.iter().map(|(id, chars, _)| run(id, Engine::Ruff, *chars)).collect();
        let called = Cell::new(0);
        let got = rule_counts(&runs, &rf, true, Some(&seen), &|r| {
            assert!(r.raw_chars.is_some() && r.rule != "w", "{name}");
            called.set(called.get() + 1);
            inputs.iter().find(|(id, _, _)| *id == r.rule).unwrap().2.map(str::to_string)
        });
        assert_eq!(got, (expected, returned.into_iter().map(str::to_string).collect()), "{name}");
        assert_eq!(called.get(), calls, "{name}");
    }
}
