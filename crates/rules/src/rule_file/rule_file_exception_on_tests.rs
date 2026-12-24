// codechi:test zut

use crate::{Date, Engine, Exception, Finding, Kind, RelPath, RuleFile, Severity};
use std::path::{Path, PathBuf};

fn file(exceptions: Vec<Exception>) -> RuleFile {
    let mut file = RuleFile::new(PathBuf::from("."));
    file.exceptions = exceptions;
    file
}

fn finding(rule: &str, path: &str) -> Finding {
    Finding {
        rule: rule.to_string(),
        engine: Engine::Clippy,
        kind: Kind::Quality,
        severity: Severity::Error,
        owner: None,
        path: RelPath::new(path),
        line: Some(3),
        col: Some(9),
        what: "used `unwrap()` on a Result".to_string(),
        fix: "Return a typed error.".to_string(),
        library: None,
        sample: None,
    }
}

fn day(year: u16, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap()
}

fn dated(reason: &str, expires: Option<Date>) -> Exception {
    Exception { expires, ..Exception::new("no-unwrap", "src/a.rs", reason, "Bob, 2026-11-17") }
}

#[test]
fn a_covering_exception_holds_through_its_expires_day() {
    let ends = dated("startup only", Date::new(2026, 12, 31));
    let open = dated("startup only", None);
    let rows: [(&str, &Exception, Date, Option<&Exception>); 4] = [
        ("day before expires", &ends, day(2026, 12, 30), Some(&ends)),
        ("expires day", &ends, day(2026, 12, 31), Some(&ends)),
        ("day after expires", &ends, day(2027, 1, 1), None),
        ("no expires", &open, day(2099, 12, 31), Some(&open)),
    ];
    for (name, exception, on, expected) in rows {
        let rules = file(vec![exception.clone()]);
        assert_eq!(rules.exception_on(&finding("no-unwrap", "src/a.rs"), on), expected, "{name}");
    }
}

#[test]
fn an_expired_exception_is_passed_over_for_a_later_one_that_holds() {
    let rules = file(vec![dated("startup only", Date::new(2026, 1, 1)), dated("until the rewrite", None)]);
    let expected = dated("until the rewrite", None);
    let rows: [(&str, Finding, Option<&Exception>); 3] = [
        ("later one holds", finding("no-unwrap", "src/a.rs"), Some(&expected)),
        ("none covers", finding("no-unwrap", "src/b.rs"), None),
        ("other rule", finding("no-expect", "src/a.rs"), None),
    ];
    for (name, hit, want) in rows {
        assert_eq!(rules.exception_on(&hit, day(2026, 11, 21)), want, "{name}");
    }
}

#[test]
fn the_first_of_two_covering_exceptions_that_hold_wins() {
    let rules = file(vec![dated("startup only", Date::new(2099, 12, 31)), dated("until the rewrite", None)]);
    let hit = rules.exception_on(&finding("no-unwrap", "src/a.rs"), day(2026, 11, 27));
    assert_eq!(hit.map(|e| e.reason.as_str()), Some("startup only"));
}

#[test]
fn no_exceptions_give_no_match() {
    assert_eq!(file(vec![]).exception_on(&finding("no-unwrap", "src/a.rs"), day(2026, 11, 27)), None);
}

#[test]
fn an_exception_with_what_covers_only_findings_whose_what_contains_it() {
    let text = "version = 1\n[[rule]]\nid = \"no-bool\"\nengine = \"clippy\"\ncheck = \"clippy::all\"\nfix = \"f\"\n[[exception]]\nrule = \"no-bool\"\npath = \"src/a.rs\"\nwhat = \"isArchived\"\nreason = \"legacy\"\napproved = \"reviewer\"\nexpires = \"2099-12-31\"\n";
    let rules = RuleFile::parse(text, Path::new(".")).expect("rule and exception are valid");
    let rows = [
        ("what contained", "stored Bool isArchived on Order", Some(Some("isArchived"))),
        ("what not contained", "stored Bool isPaid on Order", None),
    ];
    for (label, what, expected) in rows {
        let hit = Finding { what: what.to_string(), ..finding("no-bool", "src/a.rs") };
        let matched = rules.exception_on(&hit, day(2026, 11, 27));
        assert_eq!(matched.map(|exception| exception.what.as_deref()), expected, "{label}");
    }
}
