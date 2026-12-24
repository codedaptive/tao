// codechi:test zut
use super::vale_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{Engine, Rule};
use std::path::{Path, PathBuf};

#[test]
fn vale_reads_lists_the_config_vale_finds_or_the_rule_config() {
    let rows: [(&str, Option<&str>, &[&str], &[&str]); 12] = [
        ("unreadable named config", Some("unreadable.ini"), &["/r/docs/unreadable.ini", "/r/docs/.vale.ini"], &[]),
        ("missing named config", Some("missing.ini"), &["/r/docs/.vale.ini"], &[]),
        (".vale before _vale", None, &["/r/docs/.vale", "/r/docs/_vale"], &["/r/docs/.vale"]),
        ("vale.ini before .vale.ini", None, &["/r/docs/vale.ini", "/r/docs/.vale.ini"], &["/r/docs/vale.ini"]),
        (".vale.ini before _vale.ini", None, &["/r/docs/.vale.ini", "/r/docs/_vale.ini"], &["/r/docs/.vale.ini"]),
        ("no config anywhere", None, &[], &[]),
        ("the folder's .vale.ini", None, &["/r/docs/.vale.ini"], &["/r/docs/.vale.ini"]),
        ("_vale before vale.ini", None, &["/r/docs/vale.ini", "/r/docs/_vale"], &["/r/docs/_vale"]),
        ("the last name, _vale.ini", None, &["/r/docs/_vale.ini"], &["/r/docs/_vale.ini"]),
        ("the nearest folder over an earlier name above", None, &["/r/.vale", "/r/docs/vale.ini"], &["/r/docs/vale.ini"]),
        ("a config above the repository top", None, &["/.vale.ini"], &["/.vale.ini"]),
        ("the rule config stands in", Some("cfg/rule.ini"), &["/r/docs/cfg/rule.ini", "/r/docs/.vale.ini"], &["/r/docs/cfg/rule.ini"]),
    ];
    for (name, config, present, want) in rows {
        let env = |_: &str| None;
        let mut fs = present.iter().fold(FakeFiles::new(), |fs, path| fs.with_file(path, ""));
        if config == Some("unreadable.ini") {
            fs = fs.with_failing_call(ports_fakes::FilesOp::ReadBytes, 1, ports::FileError::Other("denied".into()));
        }
        let at = ReadsAt {
            files: &[], folder: Path::new("/r/docs"), top: Path::new("/r"),
            fs: &fs,
            env: &env,
        };
        let mut rule = Rule::new("v", Engine::Vale, "Vale.Spelling");
        rule.config = config.map(str::to_string);
        let want: Vec<PathBuf> = want.iter().map(PathBuf::from).collect();
        assert_eq!(vale_reads(&rule, &at), want, "{name}");
    }
}
