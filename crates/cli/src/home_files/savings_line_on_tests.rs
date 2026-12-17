// codechi:test zit
//! ZUT for savings_line_on: the switch's order (SPEC-savings, The switch).

use super::savings_line_on;

#[test]
fn savings_line_on_takes_the_first_that_applies() {
    let rows: [(&str, &[(&str, &str)], Option<bool>, bool); 14] = [
        ("nothing", &[], None, false),
        ("env 1", &[("CCTAO_TOKENS_SAVED", "1")], None, true),
        ("env 0", &[("CCTAO_TOKENS_SAVED", "0")], None, false),
        ("env other value ignored", &[("CCTAO_TOKENS_SAVED", "yes")], None, false),
        ("env other value falls to config", &[("CCTAO_TOKENS_SAVED", "true")], Some(true), true),
        ("config true", &[], Some(true), true),
        ("config false", &[], Some(false), false),
        ("env 1 beats config false", &[("CCTAO_TOKENS_SAVED", "1")], Some(false), true),
        ("env 0 beats config true", &[("CCTAO_TOKENS_SAVED", "0")], Some(true), false),
        ("env 0 beats CODETEAM_SESSION", &[("CCTAO_TOKENS_SAVED", "0"), ("CODETEAM_SESSION", "team")], None, false),
        ("CODETEAM_SESSION plain", &[("CODETEAM_SESSION", "team")], None, true),
        ("CODETEAM_SESSION not plain", &[("CODETEAM_SESSION", "a/b")], None, false),
        ("CCTAO_SESSION alone", &[("CCTAO_SESSION", "mine")], None, false),
        ("config false beats CODETEAM_SESSION", &[("CODETEAM_SESSION", "team")], Some(false), false),
    ];
    for (name, vars, config, expected) in rows {
        let env = |key: &str| vars.iter().find(|(k, _)| *k == key).map(|(_, v)| v.to_string());
        assert_eq!(savings_line_on(&env, config), expected, "{name}");
    }
}
