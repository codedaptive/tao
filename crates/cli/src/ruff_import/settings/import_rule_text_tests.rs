// codechi:test zut

use std::collections::BTreeMap;

use super::import_rule_text::import_rule_text;
use super::import_rules::ImportRules;
use super::new_ruff_rule::NewRuffRule;
use super::rule_gain::RuleGain;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn globs(per_file: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    per_file.iter().map(|(g, c)| (g.to_string(), strings(c))).collect()
}

fn new(id: &str, check: &str, ignore: &[&str], per_file: &[(&str, &[&str])], config: Option<&str>) -> ImportRules {
    let config = config.map(str::to_string);
    let (ignore, per_file_ignores) = (strings(ignore), globs(per_file));
    let rule = NewRuffRule { id: id.into(), check: check.into(), ignore, per_file_ignores, config };
    ImportRules { new_rules: vec![rule], ..ImportRules::default() }
}

fn gain(id: &str, from_set: bool, ignore: &[&str], per_file: &[(&str, &[&str])]) -> ImportRules {
    config_gain(id, from_set, ignore, per_file, None)
}

fn config_gain(
    id: &str,
    from_set: bool,
    ignore: &[&str],
    per_file: &[(&str, &[&str])],
    config: Option<&str>,
) -> ImportRules {
    let (ignore, per_file_ignores, config) = (strings(ignore), globs(per_file), config.map(str::to_string));
    let gain = RuleGain { id: id.into(), from_set, ignore, per_file_ignores, config };
    ImportRules { gains: vec![gain], ..ImportRules::default() }
}

const RULE_E: &str = "[[rule]]\nid = \"ruff-e\"\nengine = \"ruff\"\nkind = \"quality\"\ncheck = \"E\"\n\
severity = \"warning\"\nfix = \"Follow ruff's advice for E, or turn it off in tao.toml.\"\n";
const INLINE_REFUSED: &str =
    "rule mine gives its params inline or across lines; move the params to params.ignore = ... lines, then import \
again.";

#[test]
fn import_rule_text_rows() {
    let with_comments = "# My rules\nversion = 1 # the version\n\n[[rule]]\nid = \"a\" # mine\nengine = \"clippy\"";
    let rows: Vec<(&str, &str, ImportRules, Result<(String, Vec<&str>), String>)> = vec![
        (
            "first rule in an empty file",
            "",
            new("ruff-e", "E", &[], &[], None),
            Ok((RULE_E.to_string(), vec!["rule ruff-e"])),
        ),
        (
            "glob keys with quotes and a control character",
            "",
            new("ruff-e", "E", &[], &[("a\"b", &["E3"]), ("a\"'b", &["E2"]), ("a\u{1}b", &["E1"])], None),
            Ok((
                format!(
                    "{RULE_E}{}\n",
                    r#"params.per_file_ignores = { "a\u0001b" = ["E1"], "a\"'b" = ["E2"], 'a"b' = ["E3"] }"#
                ),
                vec!["rule ruff-e"],
            )),
        ),
        (
            "gain for an absent rule",
            "version = 1\n",
            gain("absent", false, &["E7"], &[]),
            Err("the rule file has no [[rule]] with id \"absent\".".to_string()),
        ),
        (
            "ignore is a string",
            "[[rule]]\nid = \"mine\"\nparams.ignore = \"E501\"\n",
            gain("mine", false, &["E7"], &[]),
            Err("rule mine: params.ignore is not a list of strings.".to_string()),
        ),
        (
            "per-file ignores is an array",
            "[[rule]]\nid = \"mine\"\nparams.per_file_ignores = [\"a\"]\n",
            gain("mine", false, &[], &[("a/*", &["E7"])]),
            Err("rule mine: params.per_file_ignores is not a table of lists of strings.".to_string()),
        ),
        (
            "per-file glob has a string value",
            "[[rule]]\nid = \"mine\"\nparams.per_file_ignores = { \"a/*\" = \"E1\" }\n",
            gain("mine", false, &[], &[("a/*", &["E7"])]),
            Err("rule mine: params.per_file_ignores is not a table of lists of strings.".to_string()),
        ),
        (
            "only the second rule matches",
            "[[rule]]\nid = \"other\"\n[[rule]]\nid = \"mine\"\n",
            gain("mine", false, &["E7"], &[]),
            Ok((
                "[[rule]]\nid = \"other\"\n[[rule]]\nid = \"mine\"\nparams.ignore = [\"E7\"]\n".to_string(),
                vec!["params of mine"],
            )),
        ),
        (
            "invalid TOML with an empty plan",
            "a = ]\n",
            ImportRules::default(),
            Err("the edited rule file does not parse: TOML parse error at line 1, column 5".to_string()),
        ),
        (
            "invalid key inside a multiline fix",
            "[[rule]]\nid = \"mine\"\nfix = \"\"\"\nparams.ignore x = [\"E1\"]\n\"\"\"\n",
            gain("mine", false, &["E7"], &[]),
            Ok((
                "[[rule]]\nid = \"mine\"\nfix = \"\"\"\nparams.ignore x = [\"E1\"]\n\"\"\"\nparams.ignore = [\"E7\"]\n"
                    .to_string(),
                vec!["params of mine"],
            )),
        ),
        (
            "hash in a code before a comment",
            "[[rule]]\nid = \"mine\"\nparams.ignore = [\"E#1\"] # c\n",
            gain("mine", false, &["E7"], &[]),
            Ok(("[[rule]]\nid = \"mine\"\nparams.ignore = [\"E#1\", \"E7\"] # c\n".to_string(), vec!["params of mine"])),
        ),
        (
            "empty params table",
            "[[rule]]\nid = \"mine\"\n\n[rule.params]\n",
            gain("mine", false, &["E7"], &[]),
            Ok(("[[rule]]\nid = \"mine\"\n\n[rule.params]\nignore = [\"E7\"]\n".to_string(), vec!["params of mine"])),
        ),
        (
            "params alone after an unterminated id line",
            "[[rule]]\nid = \"mine\"",
            gain("mine", false, &["E7"], &[]),
            Ok(("[[rule]]\nid = \"mine\"\nparams.ignore = [\"E7\"]\n".to_string(), vec!["params of mine"])),
        ),
        (
            "empty ignore list",
            "[[rule]]\nid = \"mine\"\nparams.ignore = []\n",
            gain("mine", false, &["E7"], &[]),
            Ok(("[[rule]]\nid = \"mine\"\nparams.ignore = [\"E7\"]\n".to_string(), vec!["params of mine"])),
        ),
        (
            "appended after a file with comments and no last line ending",
            with_comments,
            new("ruff-e", "E", &["E501"], &[("tests/*", &["E402"])], Some("tao-ruff.toml")),
            Ok((
                format!("{with_comments}\n\n{RULE_E}config = \"tao-ruff.toml\"\nparams.ignore = [\"E501\"]\n\
params.per_file_ignores = {{ \"tests/*\" = [\"E402\"] }}\n"),
                vec!["rule ruff-e"],
            )),
        ),
        (
            "CRLF kept",
            "version = 1\r\n",
            new("ruff-e", "E", &[], &[], None),
            Ok((format!("version = 1\r\n\r\n{}", RULE_E.replace('\n', "\r\n")), vec!["rule ruff-e"])),
        ),
        (
            "a glob string written literal when it holds a backslash and no apostrophe, else basic",
            "version = 1\n",
            new("ruff-e", "E", &[], &[("win\\*.py", &["E402"]), ("it's\\x", &["E1"])], None),
            Ok((
                format!(
                    "version = 1\n\n{RULE_E}{}\n",
                    r#"params.per_file_ignores = { "it's\\x" = ["E1"], 'win\*.py' = ["E402"] }"#
                ),
                vec!["rule ruff-e"],
            )),
        ),
        (
            "config alone: after the rule's last key line, before its comments and its [rule.params] table",
            "[[rule]]\nid = \"mine\"\ncheck = \"E5\" # long\n# note\n\n[rule.params]\nignore = [\"E501\"]\n",
            config_gain("mine", false, &[], &[], Some("tao-ruff.toml")),
            Ok((
                "[[rule]]\nid = \"mine\"\ncheck = \"E5\" # long\nconfig = \"tao-ruff.toml\"\n# note\n\n\
[rule.params]\nignore = [\"E501\"]\n"
                    .to_string(),
                vec!["config of mine"],
            )),
        ),
        (
            "config then params, after a last line with no ending",
            "[[rule]]\nid = \"mine\"\ncheck = \"E5\"",
            config_gain("mine", false, &["E501"], &[], Some("tao-ruff.toml")),
            Ok((
                "[[rule]]\nid = \"mine\"\ncheck = \"E5\"\nconfig = \"tao-ruff.toml\"\n\
params.ignore = [\"E501\"]\n"
                    .to_string(),
                vec!["config of mine", "params of mine"],
            )),
        ),
        (
            "own rule with no params: lines after its last key",
            "[[rule]]\nid = \"mine\"\nexclude = [\n  [\"a\"],\n]\n# note\n\n[[rule]]\nid = \"other\"\n",
            gain("mine", false, &["E501"], &[("t/*", &["E402"])]),
            Ok((
                "[[rule]]\nid = \"mine\"\nexclude = [\n  [\"a\"],\n]\nparams.ignore = [\"E501\"]\n\
params.per_file_ignores = { \"t/*\" = [\"E402\"] }\n# note\n\n[[rule]]\nid = \"other\"\n"
                    .to_string(),
                vec!["params of mine", "params of mine"],
            )),
        ),
        (
            "union into a one-line params.ignore, comment kept",
            "[[rule]]\nid = \"mine\"\nparams.ignore = [\"E501\", \"E7\"]  # long lines\n",
            gain("mine", false, &["E7", "E402"], &[]),
            Ok((
                "[[rule]]\nid = \"mine\"\nparams.ignore = [\"E501\", \"E7\", \"E402\"]  # long lines\n".to_string(),
                vec!["params of mine"],
            )),
        ),
        (
            "a [rule.params] table: per glob union, then a new key in it",
            "[[rule]]\nid = \"mine\"\n\n[rule.params]\nper_file_ignores = { \"a/*\" = [\"E1\"] } # x\n",
            gain("mine", false, &["E9"], &[("a/*", &["E2"]), ("b/*", &["E3"])]),
            Ok((
                "[[rule]]\nid = \"mine\"\n\n[rule.params]\n\
per_file_ignores = { \"a/*\" = [\"E1\", \"E2\"], \"b/*\" = [\"E3\"] } # x\nignore = [\"E9\"]\n"
                    .to_string(),
                vec!["params of mine", "params of mine"],
            )),
        ),
        (
            "a set's rule with an override",
            "baseline = [\"standard@1\"]\n\n[[override]]\nrule = \"tm-python-unused-import\"\nexclude = [\"gen/**\"]\n",
            gain("tm-python-unused-import", true, &["F401"], &[]),
            Ok((
                "baseline = [\"standard@1\"]\n\n[[override]]\nrule = \"tm-python-unused-import\"\n\
exclude = [\"gen/**\"]\n\
params.ignore = [\"F401\"]\n"
                    .to_string(),
                vec!["params of tm-python-unused-import"],
            )),
        ),
        (
            "a set's rule with no override gets one",
            "baseline = [\"standard@1\"]\n",
            gain("tm-python-unused-import", true, &["F401"], &[]),
            Ok((
                "baseline = [\"standard@1\"]\n\n[[override]]\nrule = \"tm-python-unused-import\"\n\
params.ignore = [\"F401\"]\n"
                    .to_string(),
                vec!["override of tm-python-unused-import"],
            )),
        ),
        (
            "inline params refused",
            "[[rule]]\nid = \"mine\"\nparams = { ignore = [\"E501\"] }\n",
            gain("mine", false, &["E7"], &[]),
            Err(INLINE_REFUSED.to_string()),
        ),
        (
            "a value across lines refused",
            "[[rule]]\nid = \"mine\"\nparams.ignore = [\n  \"E501\",\n]\n",
            gain("mine", false, &["E7"], &[]),
            Err(INLINE_REFUSED.to_string()),
        ),
    ];
    for (name, text, plan, expected) in rows {
        let whats = |added: Vec<(String, String)>| added.into_iter().map(|(what, _)| what).collect::<Vec<_>>();
        let got = import_rule_text(text, &plan).map(|edit| (edit.text, whats(edit.added)));
        let expected = expected.map(|(text, whats)| (text, whats.into_iter().map(str::to_string).collect::<Vec<_>>()));
        assert_eq!(got, expected, "{name}");
    }
}
