// codechi:test zut
//! ZUT for parse_user_config: the two keys, `savings_line` None and `state` true when absent, and one-line errors.

use super::{parse_user_config, UserConfig};

#[test]
fn parse_user_config_reads_savings_line_and_state() {
    let config = |savings_line, state| Ok(UserConfig { savings_line, state, ..UserConfig::default() });
    let overrides = |settings: &[rules::HomeSetting], problems: &[&str]| {
        let mut value = crate::refusal_overrides::RefusalOverrides::default();
        for &setting in settings { value.set(setting); }
        Ok(UserConfig { overrides: value, overrides_table: true, override_problems: problems.iter().map(|s| format!("[refusal_overrides] {s}")).collect(), ..UserConfig::default() })
    };
    let cases: Vec<(&str, &str, Result<UserConfig, String>)> = vec![
        ("all settings", "[refusal_overrides]\nconfig_through_link = true\ninstall_record_through_links = true\nrecords_through_links = true", overrides(&[rules::HomeSetting::ConfigThroughLink, rules::HomeSetting::InstallRecordThroughLinks, rules::HomeSetting::RecordsThroughLinks], &[])),
        ("false", "[refusal_overrides]\nrecords_through_links = false", overrides(&[], &[])),
        ("bad key", "[refusal_overrides]\nnope = true", overrides(&[], &["nope: not a setting of the user's config"])),
        ("bad value", "[refusal_overrides]\nrecords_through_links = 1", overrides(&[], &["records_through_links: must be true"])),
        ("string value", "[refusal_overrides]\nrecords_through_links = \"true\"", overrides(&[], &["records_through_links: must be true"])),
        ("table value", "[refusal_overrides.records_through_links]\nx = 1", overrides(&[], &["records_through_links: must be true"])),
        ("sorted escaped problems", "[refusal_overrides]\nz = 1\n\"a\\nb\" = true", overrides(&[], &["a\\nb: not a setting of the user's config", "z: not a setting of the user's config"])),
        ("empty table", "[refusal_overrides]", overrides(&[], &[])),
        ("not a table", "state = false\nsavings_line = true\nrefusal_overrides = 1", Ok(UserConfig {
            savings_line: Some(true), state: false, overrides: crate::refusal_overrides::RefusalOverrides::default(),
            overrides_table: true, override_problems: vec!["[refusal_overrides]: must be a table".into()],
        })),
        ("empty", "", config(None, true)),
        ("comment only", "# c\n", config(None, true)),
        ("savings_line false", "savings_line = false", config(Some(false), true)),
        ("savings_line true", "savings_line = true", config(Some(true), true)),
        ("state false", "state = false\n", config(None, false)),
        ("both", "savings_line = false\nstate = false\n", config(Some(false), false)),
        ("savings_line not bool", "savings_line = 0", Err("savings_line must be true or false".into())),
        ("state not bool", "state = \"off\"", Err("state must be true or false".into())),
        ("unknown key", "colour = 1", Err("unknown key `colour`".into())),
        ("unknown beside a valid key", "savings_line = false\nx = 1", Err("unknown key `x`".into())),
        ("unknown beside state", "state = true\nx = 1", Err("unknown key `x`".into())),
        ("first unknown in sorted order", "z = 1\na = 2", Err("unknown key `a`".into())),
        ("state table is not a bool", "[state]\nx = 1", Err("state must be true or false".into())),
        ("newline in key escaped", "\"a\\nb\" = 1", Err("unknown key `a\\nb`".into())),
    ];
    for (name, text, expected) in cases {
        assert_eq!(parse_user_config(text), expected, "{name}");
    }
    let why = parse_user_config("savings_line = ").unwrap_err();
    assert!(!why.is_empty() && !why.contains('\n'), "not TOML: {why:?}");
}
