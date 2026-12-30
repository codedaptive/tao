// codechi:test zut
use super::{validate_user_config, UserConfig};

#[test]
fn validate_user_config_applies_the_shared_rules_to_a_read_table() {
    let cases = [
        ("", Ok(UserConfig { savings_line: None, state: true, ..UserConfig::default() })),
        (
            "state = false\nsavings_line = true\n",
            Ok(UserConfig { savings_line: Some(true), state: false, ..UserConfig::default() }),
        ),
        ("state = 1\n", Err("state must be true or false".to_string())),
        ("colour = 1\n", Err("unknown key `colour`".to_string())),
    ];
    for (text, expected) in cases {
        assert_eq!(validate_user_config(&text.parse::<toml::Table>().unwrap()), expected, "{text}");
    }
}
