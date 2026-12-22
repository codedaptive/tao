// codechi:test zut
use super::eslint_reads;
use crate::reads_at::ReadsAt;
use rules::{Engine, RelPath, Rule};
use std::path::{Path, PathBuf};

#[test]
fn eslint_reads_lists_applicable_configs() {
    let rows: &[(Option<&str>, &[&str], &[&str])] = &[
        (None, &[], &[]),
        (None, &["/h/eslint.config.mjs", "/h/r/app/sub/eslint.config.cts", "/h/r/app/sub/eslint.config.js"],
            &["/h/eslint.config.mjs", "/h/r/app/sub/eslint.config.js"]),
        (None, &["/h/r/eslint.config.ts", "/h/r/app/eslint.config.mts"], &["/h/r/app/eslint.config.mts"]),
        (Some("own.js"), &["/h/r/app/own.js", "/h/r/app/eslint.config.js"], &["/h/r/app/own.js"]),
        (None, &["/h/r/app/eslint-suppressions.json"], &["/h/r/app/eslint-suppressions.json"]),
    ];
    for &(config, present, expected) in rows {
        let mut rule = Rule::new("r", Engine::Eslint, "no-debugger");
        rule.config = config.map(String::from);
        let at = ReadsAt {
            folder: Path::new("/h/r/app"), top: Path::new("/h/r"),
            files: &[RelPath::new("a.js"), RelPath::new("sub/b.js")],
            read: &|path| present.iter().any(|file| Path::new(file) == path).then(String::new),
            fs: &ports_fakes::FakeFiles::new(),
            env: &|key| match key {
                "HOME" => Some("/h".into()),
                "XDG_CONFIG_HOME" => Some("/x".into()),
                _ => None,
            },
        };
        assert_eq!(eslint_reads(&rule, &at), expected.iter().map(PathBuf::from).collect::<Vec<_>>(), "{present:?}");
    }
}
