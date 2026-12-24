// codechi:test zut
use super::pick_caused;
use rules::{Engine, Finding, Kind, RelPath, Severity};
use std::collections::BTreeMap;
use std::ops::Range;

fn finding(rule: &str, path: &str, line: Option<u32>, what: &str) -> Finding {
    Finding::new(rule, (Engine::Clippy, Kind::Quality, Severity::Error), RelPath::new(path), line, None, what, "fix")
}

fn with_text(finding: Finding, text: &str) -> (Finding, Vec<u8>) {
    (finding, text.as_bytes().to_vec())
}

struct Case {
    name: &'static str,
    head: Vec<(Finding, Vec<u8>)>,
    base: Vec<(Finding, Vec<u8>)>,
    renamed: BTreeMap<String, String>,
    added: BTreeMap<String, Vec<Range<u32>>>,
    change_rules: Vec<&'static str>,
    expected: Vec<Finding>,
}

#[test]
fn compares_findings_and_keeps_change_rules() {
    let f = |path, line, what| finding("r", path, line, what);
    let at_col = |col| Finding { col, ..f("a", Some(1), "old") };
    let git = Finding::new(
        "git-rule",
        (Engine::Git, Kind::Quality, Severity::Error),
        RelPath::new("a"),
        None,
        None,
        "change",
        "fix",
    );
    let cases = vec![
        Case { name: "unchanged line, base lacks finding",
            head: vec![with_text(f("a", Some(1), "new"), "same")], base: vec![],
            renamed: BTreeMap::new(), added: BTreeMap::new(), change_rules: vec![],
            expected: vec![f("a", Some(1), "new")] },
        Case { name: "moved line", head: vec![with_text(f("a", Some(2), "old"), " old \r")],
            base: vec![with_text(f("a", Some(1), "old"), "old")],
            renamed: BTreeMap::new(), added: BTreeMap::new(), change_rules: vec![], expected: vec![] },
        Case { name: "another rule", head: vec![with_text(finding("q", "a", Some(1), "old"), "line")],
            base: vec![with_text(f("a", Some(1), "old"), "line")],
            renamed: BTreeMap::new(), added: BTreeMap::new(), change_rules: vec![],
            expected: vec![finding("q", "a", Some(1), "old")] },
        Case { name: "changed line text", head: vec![with_text(f("a", Some(1), "old"), "changed")],
            base: vec![with_text(f("a", Some(1), "old"), "line")],
            renamed: BTreeMap::new(), added: BTreeMap::new(), change_rules: vec![],
            expected: vec![f("a", Some(1), "old")] },
        Case { name: "changed digits", head: vec![with_text(f("a", Some(1), "complexity 12 > 10"), "line")],
            base: vec![with_text(f("a", Some(1), "complexity 9 > 8"), "line")],
            renamed: BTreeMap::new(), added: BTreeMap::new(), change_rules: vec![], expected: vec![] },
        Case { name: "changed name", head: vec![with_text(f("a", Some(1), "unused beta"), "line")],
            base: vec![with_text(f("a", Some(1), "unused alpha"), "line")],
            renamed: BTreeMap::new(), added: BTreeMap::new(), change_rules: vec![],
            expected: vec![f("a", Some(1), "unused beta")] },
        Case { name: "no line, new message", head: vec![with_text(f("a", None, "advisory 2"), "")],
            base: vec![with_text(f("a", None, "advisory 1"), "")],
            renamed: BTreeMap::new(), added: BTreeMap::new(), change_rules: vec![],
            expected: vec![f("a", None, "advisory 2")] },
        Case { name: "no line, same message", head: vec![with_text(f("a", None, "advisory 1"), "")],
            base: vec![with_text(f("a", None, "advisory 1"), "")],
            renamed: BTreeMap::new(), added: BTreeMap::new(), change_rules: vec![], expected: vec![] },
        Case { name: "renamed", head: vec![with_text(f("new", Some(1), "old"), "line")],
            base: vec![with_text(f("old", Some(1), "old"), "line")],
            renamed: BTreeMap::from([("old".into(), "new".into())]), added: BTreeMap::new(),
            change_rules: vec![], expected: vec![] },
        Case { name: "copied", head: vec![with_text(f("new", Some(1), "old"), "line")],
            base: vec![with_text(f("old", Some(1), "old"), "line")],
            renamed: BTreeMap::new(), added: BTreeMap::new(), change_rules: vec![],
            expected: vec![f("new", Some(1), "old")] },
        Case { name: "added line counted new before report order",
            head: vec![
                with_text(f("a", Some(3), "old"), "line"),
                with_text(f("a", Some(1), "old"), "line"),
                with_text(f("a", Some(2), "old"), "line"),
            ],
            base: vec![with_text(f("a", Some(1), "old"), "line")],
            renamed: BTreeMap::new(), added: BTreeMap::from([("a".into(), vec![1..2])]),
            change_rules: vec![], expected: vec![f("a", Some(3), "old"), f("a", Some(1), "old")] },
        Case { name: "missing column precedes a numbered column",
            head: vec![with_text(at_col(Some(5)), "line"), with_text(at_col(None), "line")],
            base: vec![with_text(at_col(Some(5)), "line")],
            renamed: BTreeMap::new(), added: BTreeMap::new(), change_rules: vec![],
            expected: vec![at_col(Some(5))] },
        Case { name: "numbered columns ascend",
            head: vec![with_text(at_col(Some(7)), "line"), with_text(at_col(Some(3)), "line")],
            base: vec![with_text(at_col(Some(7)), "line")],
            renamed: BTreeMap::new(), added: BTreeMap::new(), change_rules: vec![],
            expected: vec![at_col(Some(7))] },
        Case { name: "more base than head findings of one key",
            head: vec![with_text(f("a", Some(1), "old"), "line")],
            base: vec![with_text(f("a", Some(1), "old"), "line"), with_text(f("a", Some(1), "old"), "line")],
            renamed: BTreeMap::new(), added: BTreeMap::new(), change_rules: vec![], expected: vec![] },
        Case { name: "no line against an empty line text", head: vec![with_text(f("a", None, "x"), "")],
            base: vec![with_text(f("a", Some(1), "x"), "")],
            renamed: BTreeMap::new(), added: BTreeMap::new(), change_rules: vec![],
            expected: vec![f("a", None, "x")] },
        Case { name: "change rules",
            head: vec![with_text(git.clone(), ""), with_text(finding("count", "a", Some(1), "same"), "line")],
            base: vec![with_text(git.clone(), ""), with_text(finding("count", "a", Some(1), "same"), "line")],
            renamed: BTreeMap::new(), added: BTreeMap::new(), change_rules: vec!["count"],
            expected: vec![git, finding("count", "a", Some(1), "same")] },
    ];
    for case in cases {
        assert_eq!(
            pick_caused(case.head, case.base, &case.renamed, &case.added, &case.change_rules),
            case.expected,
            "{}",
            case.name
        );
    }
}
