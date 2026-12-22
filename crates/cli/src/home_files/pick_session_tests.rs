// codechi:test zut
//! Unit tests for pick_session: which variable names the session, and a name that is not plain.

use super::pick_session;

#[test]
fn pick_session_prefers_cctao_session_and_drops_names_that_are_not_plain() {
    let rows: [(&str, Option<&str>, Option<&str>, Option<&str>); 9] = [
        ("nothing set", None, None, None),
        ("CCTAO_SESSION alone", Some("mine"), None, Some("mine")),
        ("CODETEAM_SESSION alone", None, Some("team"), Some("team")),
        ("CCTAO_SESSION wins", Some("mine"), Some("team"), Some("mine")),
        ("empty CCTAO_SESSION falls through", Some(""), Some("team"), Some("team")),
        ("both empty", Some(""), Some(""), None),
        ("CODETEAM_SESSION not plain", None, Some("a:b"), None),
        ("CCTAO_SESSION not plain does not fall through", Some("a/b"), Some("ok"), None),
        ("CCTAO_SESSION with dots", Some(".."), None, None),
    ];
    for (name, cctao, codeteam, expected) in rows {
        let env = |key: &str| match key {
            "CCTAO_SESSION" => cctao.map(str::to_string),
            "CODETEAM_SESSION" => codeteam.map(str::to_string),
            _ => None,
        };
        assert_eq!(pick_session(&env).as_deref(), expected, "{name}");
    }
}
