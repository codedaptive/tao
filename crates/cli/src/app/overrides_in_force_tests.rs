// codechi:test zut
use super::overrides_in_force::overrides_in_force as subject;
use crate::refusal_overrides::RefusalOverrides;
use report::OverrideInForce;
use rules::HomeSetting;
use std::path::Path;

#[test]
fn overrides_in_force() {
    let legacy = Some(Path::new("/h/.config/cctao/config.toml"));
    let canonical = Some(Path::new("/h/.code-chi/cctao.toml"));
    let mut selected = RefusalOverrides::default();
    selected.set(HomeSetting::RecordsThroughLinks);
    let empty = RefusalOverrides::default();
    let rules = vec!["ast_grep_rule_hard_linked".to_string()];
    let rule = OverrideInForce { setting: "ast_grep_rule_hard_linked".into(), file: "/repo/tao.toml".into() };
    let config = OverrideInForce {
        setting: "records_through_links".into(),
        file: "/h/.config/cctao/config.toml".into(),
    };
    let canonical_entry = OverrideInForce {
        setting: "records_through_links".into(),
        file: "/h/.code-chi/cctao.toml".into(),
    };
    for (name, names, user, file, expected) in [
        ("none", vec![], Ok(empty), canonical, vec![]),
        ("rule only", rules.clone(), Ok(empty), canonical, vec![rule.clone()]),
        ("config only", vec![], Ok(selected), legacy, vec![config.clone()]),
        ("both", rules.clone(), Ok(selected), legacy, vec![rule.clone(), config]),
        ("canonical", rules.clone(), Ok(selected), canonical, vec![rule.clone(), canonical_entry]),
        ("untrusted config", rules.clone(), Err("untrusted".into()), canonical, vec![rule.clone()]),
        ("no home", rules, Ok(selected), None, vec![rule]),
    ] {
        assert_eq!(subject(names, Path::new("/repo/tao.toml"), &user, file), expected, "{name}");
    }
}
