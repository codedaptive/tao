// codechi:test zut
use super::{clang_tidy_cmd, parse_clang_tidy};
use crate::entry::{run_plain, version_word, Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use rules::Engine;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

const ENTRY: Entry = Entry {
    name: "clang-tidy",
    engine: Engine::ClangTidy,
    program: "clang-tidy",
    needs: &["clang-tidy"],
    never: None,
    args: &["--quiet", "--warnings-as-errors=-*"],
    pick: Pick::Arg("--checks=-*,"),
    params: Params::Args(&[]),
    config: Some("--config-file="),
    rule_config: RuleConfig::Taken,
    after: &[],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &[],
    since: &[],
    refuse: |_| None,
    rule_alias: crate::entry::no_alias,
    unknown: |_, _| None,
    read: parse_clang_tidy,
    run: run_plain,
};

#[test]
fn clang_tidy_cmd_cases() {
    let files = [PathBuf::from("a.c"), PathBuf::from("-dash/b.cpp")];
    let rows: [(&str, Option<&str>, &[&str]); 2] = [
        ("no config", None, &["--quiet", "--warnings-as-errors=-*", "--checks=-*,bugprone-branch-clone", "--config={}"]),
        ("a config", Some("tidy.yml"), &["--quiet", "--warnings-as-errors=-*", "--checks=-*,bugprone-branch-clone", "--config-file=tidy.yml"]),
    ];
    for (label, config, expected) in rows {
        let cmd = clang_tidy_cmd(&ENTRY, "bugprone-branch-clone", config, &files, Path::new("/w"), crate::fake_ports::fake_ports());
        let mut expected: Vec<OsString> = expected.iter().map(OsString::from).collect();
        expected.push(Path::new("/w").join("a.c").into_os_string());
        expected.push(Path::new("/w").join("-dash/b.cpp").into_os_string());
        assert_eq!(cmd.program, OsString::from("clang-tidy"), "{label}");
        assert_eq!(cmd.cwd, Some(PathBuf::from("/w")), "{label}");
        assert_eq!(cmd.args, expected, "{label}");
    }
}
