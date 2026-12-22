// codechi:test zut
use super::vale_reads;
use crate::reads_at::ReadsAt;
use rules::{Engine, Rule};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[test]
fn vale_reads_lists_the_config_vale_finds_or_the_rule_config() {
    let rows: [(&str, Option<&str>, &[&str], &[&str]); 7] = [
        ("no config anywhere", None, &[], &[]),
        ("the folder's .vale.ini", None, &["/r/docs/.vale.ini"], &["/r/docs/.vale.ini"]),
        ("_vale before vale.ini", None, &["/r/docs/vale.ini", "/r/docs/_vale"], &["/r/docs/_vale"]),
        ("the last name, _vale.ini", None, &["/r/docs/_vale.ini"], &["/r/docs/_vale.ini"]),
        ("the nearest folder over an earlier name above", None, &["/r/.vale", "/r/docs/vale.ini"], &["/r/docs/vale.ini"]),
        ("a config above the repository top", None, &["/.vale.ini"], &["/.vale.ini"]),
        ("the rule config stands in", Some("cfg/rule.ini"), &["/r/docs/cfg/rule.ini", "/r/docs/.vale.ini"], &["/r/docs/cfg/rule.ini"]),
    ];
    for (name, config, present, want) in rows {
        let files: HashMap<PathBuf, String> = present.iter().map(|path| (PathBuf::from(path), String::new())).collect();
        let read = |path: &Path| files.get(path).cloned();
        let env = |_: &str| None;
        let at = ReadsAt {
            files: &[], folder: Path::new("/r/docs"), top: Path::new("/r"), read: &read,
            fs: &ports_fakes::FakeFiles::new(), env: &env,
        };
        let mut rule = Rule::new("v", Engine::Vale, "Vale.Spelling");
        rule.config = config.map(str::to_string);
        let want: Vec<PathBuf> = want.iter().map(PathBuf::from).collect();
        assert_eq!(vale_reads(&rule, &at), want, "{name}");
    }
}
