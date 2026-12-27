// codechi:test zut
use super::overrides_of::overrides_of as subject;
use crate::home_files::UserConfig;
use crate::refusal_overrides::RefusalOverrides;
use rules::HomeSetting;
use std::path::Path;

#[test]
fn overrides_of() {
    let mut selected = RefusalOverrides::default();
    selected.set(HomeSetting::RecordsThroughLinks);
    let with_table = UserConfig { overrides: selected, overrides_table: true, override_problems: vec!["[refusal_overrides] a: must be true".into(), "[refusal_overrides] b: not a setting of the user's config".into()], ..UserConfig::default() };
    let why = "inside repository".to_string();
    for (name, config, untrusted, expected, stderr) in [
        ("bad config", Err("bad".into()), None, Ok(RefusalOverrides::default()), ""),
        ("untrusted table", Ok(with_table.clone()), Some(why.clone()), Err(why.clone()), "cctao: overrides in config.toml not applied: inside repository\n"),
        ("untrusted no table", Ok(UserConfig::default()), Some(why.clone()), Ok(RefusalOverrides::default()), ""),
        ("trusted", Ok(with_table), None, Ok(selected), "cctao: config.toml: [refusal_overrides] a: must be true\ncctao: config.toml: [refusal_overrides] b: not a setting of the user's config\n"),
        ("escaped", Ok(UserConfig { overrides_table: true, override_problems: vec!["[refusal_overrides] x\u{1b}: must be true".into()], ..UserConfig::default() }), None, Ok(RefusalOverrides::default()), "cctao: config.toml: [refusal_overrides] x\\u{1b}: must be true\n"),
        ("not a table", Ok(UserConfig { overrides_table: true, override_problems: vec!["[refusal_overrides]: must be a table".into()], ..UserConfig::default() }), None, Ok(RefusalOverrides::default()), "cctao: config.toml: [refusal_overrides]: must be a table\n"),
    ] {
        let mut err = Vec::new();
        assert_eq!(subject(&config, Path::new("config.toml"), untrusted, &mut err), expected, "{name}");
        assert_eq!(String::from_utf8(err).unwrap(), stderr, "{name}");
    }
}
