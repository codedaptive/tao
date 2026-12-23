// codechi:test zut
use crate::{Problem, RuleFile};
use std::path::Path;

#[test]
fn ruff_params_are_checked_when_parsing_a_rule() {
    let ignore_fix = "Write `params.ignore` as a list of selectors, e.g. `ignore = [\"E501\"]`.";
    let per_file_fix = "Write `params.per_file_ignores` as a table of glob to selectors, e.g. `per_file_ignores = { \"tests/**\" = [\"S101\"] }`.";
    let dash_fix = "A selector or glob is never an engine option: remove the leading '-'.";
    let problem = |col, what: &str, fix: &str| Problem { line: 7, col, what: what.into(), fix: fix.into() };
    // On line 7, `params = { ignore = ` has 20 characters; `["E", ` adds 6.
    // `params = { per_file_ignores = ` has 30; `{ "x" = ` adds 8, then `["E", ` adds 6.
    // For dashed values, `[` adds 1; `{ ` adds 2 before the glob, and `"tests/**" = [` adds 14.
    let rows = [
        ("ignore integer", "ruff", "{ ignore = 3 }", vec![problem(21, "`params.ignore` of rule \"r\" must be a list of strings, not integer", ignore_fix)]),
        ("ignore table", "ruff", "{ ignore = {} }", vec![problem(21, "`params.ignore` of rule \"r\" must be a list of strings, not table", ignore_fix)]),
        ("ignore item", "ruff", "{ ignore = [\"E\", true] }", vec![problem(27, "`params.ignore` of rule \"r\" must be a list of strings; item 2 is boolean", ignore_fix)]),
        ("per-file array", "ruff", "{ per_file_ignores = [] }", vec![problem(31, "`params.per_file_ignores` of rule \"r\" must be a table of glob to list of strings, not array", per_file_fix)]),
        ("per-file value", "ruff", "{ per_file_ignores = { \"x\" = \"E\" } }", vec![problem(39, "`params.per_file_ignores.\"x\"` of rule \"r\" must be a list of strings, not string", per_file_fix)]),
        ("per-file item", "ruff", "{ per_file_ignores = { \"x\" = [\"E\", 3] } }", vec![problem(45, "`params.per_file_ignores.\"x\"` of rule \"r\" must be a list of strings; item 2 is integer", per_file_fix)]),
        ("valid", "ruff", "{ ignore = [\"E501\"], per_file_ignores = { \"tests/**\" = [\"S101\"] } }", vec![]),
        ("dashed ignore", "ruff", "{ ignore = [\"-E501\"] }", vec![problem(22, "params.ignore \"-E501\" of rule \"r\" begins with '-'", dash_fix)]),
        ("dashed glob", "ruff", "{ per_file_ignores = { \"-x/**\" = [\"S\"] } }", vec![problem(33, "params.per_file_ignores \"-x/**\" of rule \"r\" begins with '-'", dash_fix)]),
        ("dashed per-file selector", "ruff", "{ per_file_ignores = { \"tests/**\" = [\"-S\"] } }", vec![problem(47, "params.per_file_ignores.\"tests/**\" \"-S\" of rule \"r\" begins with '-'", dash_fix)]),
        ("uncompiled glob", "ruff", "{ per_file_ignores = { \"a/[\" = [\"S\"] } }", vec![]),
        ("clippy wrong type", "clippy", "{ ignore = 3 }", vec![]),
        ("clippy dash", "clippy", "{ ignore = [\"-E501\"] }", vec![]),
    ];
    for (name, engine, params, expected) in rows {
        let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"{engine}\"\ncheck = \"E\"\nfix = \"f\"\nparams = {params}\n");
        let actual = RuleFile::parse(&text, Path::new(".")).err().unwrap_or_default();
        assert_eq!(actual, expected, "{name}");
    }
}
