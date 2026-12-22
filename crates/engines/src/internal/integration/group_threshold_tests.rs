// codechi:test rit
//! Zone integration test for group_threshold.rs on a real temporary folder: the pending clippy `max_nesting` member's
//! folder, named in `CLIPPY_CONF_DIR`, holds its threshold while the value lives and is gone once it is dropped.

use crate::group_threshold::group_threshold;
use crate::types::Stop;
use rules::{Rule, RuleFile};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

const RULES: &str = r#"version = 1
[[rule]]
id = "nesting"
engine = "clippy"
check = "clippy::excessive_nesting"
params = { max_nesting = 3 }
fix = "n"
[[rule]]
id = "plain"
engine = "clippy"
check = "clippy::needless_return"
fix = "p"
"#;

#[test]
fn the_first_pending_threshold_setter_gives_the_pass_its_folder() {
    let rules: Vec<Rule> = RuleFile::parse(RULES, Path::new("/no/such/folder")).unwrap().rules;
    let rules: Vec<&Rule> = rules.iter().collect();
    let stop = Stop::Failed { code: None, stderr: "unresolved".into() };
    let folder = Ok(Path::new("/no/such/folder"));
    // (case, rules, pending, folder, a folder is given)
    let rows: [(&str, &[&Rule], &[usize], Result<&Path, &Stop>, bool); 4] = [
        ("setter beside a no-param rule", &rules, &[0, 1], folder, true),
        ("no member sets it", &rules[1..], &[0], folder, false),
        ("the setter is not pending", &rules, &[1], folder, false),
        ("folder unresolved", &rules, &[0, 1], Err(&stop), false),
    ];
    for (case, members, pending, folder, given) in rows {
        let conf = group_threshold(members, pending, folder);
        assert_eq!(conf.is_some(), given, "{case}");
        let Some(conf) = conf else { continue };
        assert_eq!(conf.env.len(), 1, "{case}: {:?}", conf.env);
        assert_eq!(conf.env[0].0, OsString::from("CLIPPY_CONF_DIR"), "{case}");
        let dir = PathBuf::from(&conf.env[0].1);
        let text = std::fs::read_to_string(dir.join("clippy.toml")).unwrap();
        assert_eq!(text, "excessive-nesting-threshold = 3\n", "{case}");
        drop(conf);
        assert!(!dir.exists(), "{case}: {dir:?} kept after drop");
    }
}
