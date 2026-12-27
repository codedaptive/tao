// codechi:test zut
use super::overrides_in_force::overrides_in_force as subject;
use crate::refusal_overrides::RefusalOverrides;
use report::OverrideInForce;
use rules::HomeSetting;
use std::path::Path;

#[test]
fn overrides_in_force() {
    let home = Some(Path::new("/h"));
    let mut selected = RefusalOverrides::default();
    selected.set(HomeSetting::RecordsThroughLinks);
    let empty = RefusalOverrides::default();
    let rules = vec!["ast_grep_rule_hard_linked".to_string()];
    let rule = OverrideInForce { setting: "ast_grep_rule_hard_linked".into(), file: "/repo/tao.toml".into() };
    let config = OverrideInForce {
        setting: "records_through_links".into(),
        file: if cfg!(windows) { r"/h\.config\cctao\config.toml" } else { "/h/.config/cctao/config.toml" }.into(),
    };
    for (name, names, user, home, expected) in [
        ("none", vec![], Ok(empty), home, vec![]),
        ("rule only", rules.clone(), Ok(empty), home, vec![rule.clone()]),
        ("config only", vec![], Ok(selected), home, vec![config.clone()]),
        ("both", rules.clone(), Ok(selected), home, vec![rule.clone(), config]),
        ("untrusted config", rules.clone(), Err("untrusted".into()), home, vec![rule.clone()]),
        ("no home", rules, Ok(selected), None, vec![rule]),
    ] {
        assert_eq!(subject(names, Path::new("/repo/tao.toml"), &user, home), expected, "{name}");
    }
}
