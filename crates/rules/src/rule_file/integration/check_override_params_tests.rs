// codechi:test zit

use super::super::baseline_set::BaselineSet;
use super::super::rule_file_parse::parse_with_sets;
use crate::Problem;
use std::path::Path;

/// `pkg@1`'s one rule requires `own_package`, typed a list of strings.
const SETS: &[BaselineSet] = &[BaselineSet {
    name: "pkg",
    version: 1,
    ready: true,
    text: "version = 1\n[[rule]]\nid = \"tm-p1\"\nengine = \"ruff\"\ncheck = \"p1\"\nfix = \"f\"\n\
           required_params = [{ name = \"own_package\", type = \"strings\" }]\n\
           failing = { files = [\"a.py\"], path = \"a.py\", line = 1 }\npassing = { files = [\"a.py\"] }\n",
    yaml: &[],
    cases: &[("cases/tm-p1/failing/a.py", "x\n"), ("cases/tm-p1/passing/a.py", "x\n")],
}];

/// Each applicable rule as (id, params, not_applicable).
type Summary = (String, toml::Table, Option<String>);

#[test]
fn override_params_are_checked_against_the_types_the_set_declares() {
    let fix = "Write `own_package` as a list of strings, e.g. `own_package = [\"...\"]`.";
    let problem = |col: usize, what: &str| Problem { line: 5, col, what: what.to_string(), fix: fix.to_string() };
    let mut drawer = toml::Table::new();
    drawer.insert("own_package".to_string(), toml::Value::Array(vec![toml::Value::String("drawer".to_string())]));
    // Line 5 is the params line; `params = { own_package = ` is 25 chars, so the value starts at column 26.
    let rows: Vec<(&str, Result<Vec<Summary>, Vec<Problem>>)> = vec![
        ("[\"drawer\"]", Ok(vec![("tm-p1".to_string(), drawer, None)])),
        (
            "\"drawer\"",
            Err(vec![problem(26, "param `own_package` of baseline rule \"tm-p1\" must be a list of strings, not string")]),
        ),
        // `["drawer", ` is 11 chars from column 26: 3 starts at column 37.
        (
            "[\"drawer\", 3]",
            Err(vec![problem(
                37,
                "param `own_package` of baseline rule \"tm-p1\" must be a list of strings; item 2 is integer",
            )]),
        ),
    ];
    for (value, expected) in rows {
        let text = format!(
            "version = 1\nbaseline = [\"pkg@1\"]\n[[override]]\nrule = \"tm-p1\"\nparams = {{ own_package = {value} }}\n"
        );
        let found = parse_with_sets(&text, Path::new("."), SETS).map(|file| {
            file.rules.into_iter().map(|rule| (rule.id, rule.params, rule.not_applicable)).collect::<Vec<Summary>>()
        });
        assert_eq!(found, expected, "{value}");
    }
}

#[test]
fn ruff_override_params_are_checked_using_the_set_rule_engine() {
    let ignore_fix = "Write `params.ignore` as a list of selectors, e.g. `ignore = [\"E501\"]`.";
    let per_file_fix = "Write `params.per_file_ignores` as a table of glob to selectors, e.g. `per_file_ignores = { \"tests/**\" = [\"S101\"] }`.";
    let dash_fix = "A selector or glob is never an engine option: remove the leading '-'.";
    let problem = |col, what: &str, fix: &str| Problem { line: 5, col, what: what.into(), fix: fix.into() };
    // Line 5 has 37 chars through `params = { own_package = ["drawer"], `.
    // `ignore = ` adds 9 (and `[` adds 1); `per_file_ignores = { "t/**" = ` adds 30.
    let rows = [
        ("valid", "ignore = [\"E501\"]", vec![]),
        ("ignore integer", "ignore = 3", vec![problem(47, "`params.ignore` of baseline rule \"tm-p1\" must be a list of strings, not integer", ignore_fix)]),
        ("ignore dash", "ignore = [\"-E\"]", vec![problem(48, "params.ignore \"-E\" of baseline rule \"tm-p1\" begins with '-'", dash_fix)]),
        ("per-file value", "per_file_ignores = { \"t/**\" = \"E\" }", vec![problem(68, "`params.per_file_ignores.\"t/**\"` of baseline rule \"tm-p1\" must be a list of strings, not string", per_file_fix)]),
    ];
    for (name, params, expected) in rows {
        let text = format!("version = 1\nbaseline = [\"pkg@1\"]\n[[override]]\nrule = \"tm-p1\"\nparams = {{ own_package = [\"drawer\"], {params} }}\n");
        let actual = parse_with_sets(&text, Path::new("."), SETS).err().unwrap_or_default();
        assert_eq!(actual, expected, "{name}");
    }
}

#[test]
fn override_checks_use_the_first_matching_set_and_skip_malformed_inputs() {
    let other = BaselineSet { name: "other", text: "[[rule]]\nid = 'tm-p1'\nengine = 'clippy'", ..SETS[0] };
    let broken = BaselineSet { name: "broken", text: "[[rule", ..SETS[0] };
    let typed = &SETS[0];
    let text = "[[override]]\nrule = 'tm-p1'\nparams = { own_package = 7 }";
    let expected = Problem {
        line: 3,
        col: 26,
        what: "param `own_package` of baseline rule \"tm-p1\" must be a list of strings, not integer".into(),
        fix: "Write `own_package` as a list of strings, e.g. `own_package = [\"...\"]`.".into(),
    };
    let rows = [
        ("untyped first", text, &other, typed, vec![]),
        ("typed first", text, typed, &other, vec![expected.clone()]),
        ("broken set first", text, &broken, typed, vec![expected.clone()]),
        (
            "malformed overrides",
            "override = [7, { rule = 7, params = {} }, { rule = 'tm-p1', params = 7 },\n\
             { rule = 'tm-p1',\nparams = { own_package = 7 } }]",
            typed,
            &other,
            vec![expected],
        ),
    ];
    for (name, text, first, second, expected) in rows {
        let root = toml::de::DeTable::parse(text).unwrap();
        let mut out = Vec::new();
        let taken = [(first, 0), (second, 1)];
        super::super::check_override_params::check_override_params(text, root.get_ref(), &taken, &mut out);
        assert_eq!(out, expected, "{name}");
    }
}
