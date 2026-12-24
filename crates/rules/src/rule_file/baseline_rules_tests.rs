// codechi:test zut

use super::baseline_rules::baseline_rules_in;
use super::baseline_set::BaselineSet;
use crate::Problem;

const SETS: &[BaselineSet] = &[
    BaselineSet { name: "draft", version: 1, ready: false, text: "version = 1\n", yaml: &[], cases: &[] },
    BaselineSet {
        name: "broken",
        version: 1,
        ready: false,
        text: "version = 1\ncolour = 1\n",
        yaml: &[],
        cases: &[],
    },
];

#[test]
fn baseline_rules_in_refuses_a_malformed_entry_an_unknown_version_and_a_broken_set() {
    for (label, entry, what, fix) in [
        (
            "malformed",
            "draft@x",
            "malformed baseline entry \"draft@x\"",
            "Write the entry as a set name, '@' and a whole-number version, e.g. \"standard@1\".",
        ),
        (
            "unknown version",
            "draft@9",
            "unknown version 9 of baseline set \"draft\"",
            "Use one of: draft@1.",
        ),
        (
            "broken set",
            "broken@1",
            "baseline set broken@1 has a problem at 2:1: unknown key `colour` in the top level",
            "This is a fault in cctao's embedded set; report it with this message.",
        ),
    ] {
        let expected = Problem { line: 2, col: 13, what: what.to_string(), fix: fix.to_string() };
        assert_eq!(baseline_rules_in(entry, SETS).unwrap_err(), vec![expected], "{label}");
    }
}
