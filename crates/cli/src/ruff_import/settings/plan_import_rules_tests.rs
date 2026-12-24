// codechi:test zut

use std::collections::BTreeMap;
use std::path::Path;

use super::import_rules::ImportRules;
use super::new_ruff_rule::NewRuffRule;
use super::plan_import_rules::plan_import_rules;
use super::rule_gain::RuleGain;
use super::ruff_settings_parts::RuffSettingsParts;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn globs(per_file: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    per_file.iter().map(|(g, c)| (g.to_string(), strings(c))).collect()
}

fn new(id: &str, check: &str, ignore: &[&str], per_file: &[(&str, &[&str])], config: Option<&str>) -> NewRuffRule {
    let config = config.map(str::to_string);
    let (ignore, per_file_ignores) = (strings(ignore), globs(per_file));
    NewRuffRule { id: id.to_string(), check: check.to_string(), ignore, per_file_ignores, config }
}

fn gain(id: &str, from_set: bool, ignore: &[&str], per_file: &[(&str, &[&str])], config: Option<&str>) -> RuleGain {
    let (ignore, per_file_ignores, config) = (strings(ignore), globs(per_file), config.map(str::to_string));
    RuleGain { id: id.to_string(), from_set, ignore, per_file_ignores, config }
}

fn parts(selectors: &[&str], ignore: &[&str], per_file: &[(&str, &[&str])]) -> RuffSettingsParts {
    let (selectors, ignore, per_file_ignores) = (strings(selectors), strings(ignore), globs(per_file));
    RuffSettingsParts { selectors, ignore, per_file_ignores, others: toml::Table::new() }
}

#[test]
fn plan_import_rules_rows() {
    let silencers = |selectors: &[&str]| parts(selectors, &["E501", "W291", "F401"], &[("tests/*", &["E402", "S101"])]);
    let parse = |text: &str| rules::RuleFile::parse(text, Path::new(".")).unwrap();
    let mut inactive = parse("version = 1\n[[rule]]\nid = \"ruff-e501\"\nengine = \"ruff\"\ncheck = \"E7\"\nfix = \"x\"\n");
    inactive.not_applicable_rules = std::mem::take(&mut inactive.rules);
    let rows: Vec<(&str, RuffSettingsParts, rules::RuleFile, Option<&str>, Result<ImportRules, String>)> = vec![
        (
            "same check under clippy",
            parts(&["E501"], &["E501"], &[]),
            parse("version = 1\n[[rule]]\nid = \"mine\"\nengine = \"clippy\"\ncheck = \"E501\"\nfix = \"x\"\n"),
            None,
            Ok(ImportRules {
                new_rules: vec![new("ruff-e501", "E501", &["E501"], &[], None)],
                ..ImportRules::default()
            }),
        ),
        (
            "a not-applicable rule holds the new id",
            parts(&["E501"], &[], &[]),
            inactive,
            None,
            Err("the rule file already has a rule \"ruff-e501\"; rename that rule, then import again.".to_string()),
        ),
        (
            "matching config already set",
            parts(&["E501"], &[], &[]),
            parse("version = 1\n[[rule]]\nid = \"mine\"\nengine = \"ruff\"\ncheck = \"E501\"\nconfig = \"tao-ruff.toml\"\nfix = \"x\"\n"),
            Some("tao-ruff.toml"),
            Ok(ImportRules::default()),
        ),
        (
            "new rules take the entries they cover; the rest is not carried",
            silencers(&["E", "F4"]),
            parse("version = 1\n"),
            Some("tao-ruff.toml"),
            Ok(ImportRules {
                new_rules: vec![
                    new("ruff-e", "E", &["E501"], &[("tests/*", &["E402"])], Some("tao-ruff.toml")),
                    new("ruff-f4", "F4", &["F401"], &[], Some("tao-ruff.toml")),
                ],
                gains: vec![],
                not_carried: strings(&["ignore W291", "per-file-ignores tests/* S101"]),
                without_config: vec![],
            }),
        ),
        (
            "a silencer broader than its selector, or ALL, is carried; one that does not overlap is not",
            parts(&["E501"], &["E5", "ALL", "F401"], &[("tests/*", &["E", "S101"])]),
            parse("version = 1\n"),
            Some("tao-ruff.toml"),
            Ok(ImportRules {
                new_rules: vec![new("ruff-e501", "E501", &["E5", "ALL"], &[("tests/*", &["E"])], Some("tao-ruff.toml"))],
                gains: vec![],
                not_carried: strings(&["ignore F401", "per-file-ignores tests/* S101"]),
                without_config: vec![],
            }),
        ),
        (
            "ALL covers every code",
            silencers(&["ALL"]),
            parse("version = 1\n"),
            None,
            Ok(ImportRules {
                new_rules: vec![new(
                    "ruff-all",
                    "ALL",
                    &["E501", "W291", "F401"],
                    &[("tests/*", &["E402", "S101"])],
                    None,
                )],
                gains: vec![],
                not_carried: vec![],
                without_config: vec![],
            }),
        ),
        (
            "same check gains: own rule, a set's rule, none for a rule gaining nothing",
            silencers(&["E5", "F401", "PGH004", "W"]),
            parse("version = 1\nbaseline = [\"standard@1\"]\n[[rule]]\nid = \"mine\"\nengine = \"ruff\"\ncheck = \"E5\"\n\
fix = \"x\"\n"),
            None,
            Ok(ImportRules {
                new_rules: vec![new("ruff-w", "W", &["W291"], &[], None)],
                gains: vec![
                    gain("mine", false, &["E501"], &[], None),
                    gain("tm-python-unused-import", true, &["F401"], &[], None),
                ],
                not_carried: strings(&["per-file-ignores tests/* E402", "per-file-ignores tests/* S101"]),
                without_config: vec![],
            }),
        ),
        (
            "with a config file, own rules with no config of their own gain it; the rest are named without it",
            silencers(&["C90", "E5", "E4", "F401"]),
            parse("version = 1\nbaseline = [\"standard@1\"]\n\
[[rule]]\nid = \"bare\"\nengine = \"ruff\"\ncheck = \"C90\"\nfix = \"x\"\n\
[[rule]]\nid = \"long\"\nengine = \"ruff\"\ncheck = \"E5\"\nfix = \"x\"\n\
[[rule]]\nid = \"elsewhere\"\nengine = \"ruff\"\ncheck = \"E4\"\nconfig = \"other.toml\"\nfix = \"x\"\n\
[[rule]]\nid = \"untouched\"\nengine = \"ruff\"\ncheck = \"T20\"\nfix = \"x\"\n"),
            Some("tao-ruff.toml"),
            Ok(ImportRules {
                new_rules: vec![],
                gains: vec![
                    gain("bare", false, &[], &[], Some("tao-ruff.toml")),
                    gain("long", false, &["E501"], &[], Some("tao-ruff.toml")),
                    gain("elsewhere", false, &[], &[("tests/*", &["E402"])], None),
                    gain("tm-python-unused-import", true, &["F401"], &[], None),
                ],
                not_carried: strings(&["ignore W291", "per-file-ignores tests/* S101"]),
                without_config: strings(&[
                    "tm-python-unused-import",
                    "tm-python-unused-variable",
                    "tm-python-blanket-noqa",
                    "tm-python-complexity",
                    "tm-python-print",
                    "tm-python-bare-except",
                    "tm-python-blind-except",
                    "tm-python-commented-out-code",
                    "elsewhere",
                    "untouched",
                ]),
            }),
        ),
        (
            "a new id the rule file already holds",
            silencers(&["E"]),
            parse("version = 1\n[[rule]]\nid = \"ruff-e\"\nengine = \"ruff\"\ncheck = \"E7\"\nfix = \"x\"\n"),
            None,
            Err("the rule file already has a rule \"ruff-e\"; rename that rule, then import again.".to_string()),
        ),
    ];
    for (name, parts, existing, config, expected) in rows {
        assert_eq!(plan_import_rules(&parts, &existing, config), expected, "{name}");
    }
}
