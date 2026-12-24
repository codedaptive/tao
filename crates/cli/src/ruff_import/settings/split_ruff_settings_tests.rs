// codechi:test zut

use std::collections::BTreeMap;

use super::ruff_settings_parts::RuffSettingsParts;
use super::split_ruff_settings::split_ruff_settings;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn parts(selectors: &[&str], ignore: &[&str], per_file: &[(&str, &[&str])], others: &str) -> RuffSettingsParts {
    RuffSettingsParts {
        selectors: strings(selectors),
        ignore: strings(ignore),
        per_file_ignores: per_file.iter().map(|(g, c)| (g.to_string(), strings(c))).collect::<BTreeMap<_, _>>(),
        others: others.parse().unwrap(),
    }
}

const FULL: &str = r#"
line-length = 100
select = ["E", "F"]
extend-select = ["F", "B"]
ignore = ["E501"]
extend-ignore = ["E501", "F401"]
[per-file-ignores]
"tests/*" = ["S101"]
[lint]
select = ["UP"]
extend-ignore = ["B008"]
isort = { known-first-party = ["x"] }
[lint.extend-per-file-ignores]
"tests/*" = ["S101", "E402"]
"__init__.py" = ["F401"]
"#;

#[test]
fn split_ruff_settings_rows() {
    let rows: Vec<(&str, &str, Result<RuffSettingsParts, String>)> = vec![
        (
            "every key, top level before lint, first seen once",
            FULL,
            Ok(parts(
                &["E", "F", "B", "UP"],
                &["E501", "F401", "B008"],
                &[("__init__.py", &["F401"]), ("tests/*", &["S101", "E402"])],
                "line-length = 100\nlint.isort = { known-first-party = [\"x\"] }",
            )),
        ),
        ("integer lint", "lint = 1", Ok(parts(&[], &[], &[], "lint = 1"))),
        (
            "format table",
            "[format]\nquote-style = \"single\"\n",
            Ok(parts(&[], &[], &[], "format.quote-style = \"single\"")),
        ),
        (
            "a per-file code not in a list",
            "[per-file-ignores]\n\"a.py\" = \"E1\"\n",
            Err("per-file-ignores is not a table of lists of strings".to_string()),
        ),
        ("lint left with nothing else is dropped", "[lint]\nselect = [\"E\"]\n", Ok(parts(&["E"], &[], &[], ""))),
        ("a selector not a list", "lint.select = \"E\"\n", Err("lint.select is not a list of strings".to_string())),
        ("an ignore with a number", "extend-ignore = [1]\n", Err("extend-ignore is not a list of strings".to_string())),
        (
            "a per-file key not a table",
            "per-file-ignores = [\"x\"]\n",
            Err("per-file-ignores is not a table of lists of strings".to_string()),
        ),
    ];
    for (name, text, expected) in rows {
        assert_eq!(split_ruff_settings(&text.parse().unwrap()), expected, "{name}");
    }
}
