// codechi:test zut
use super::git_reads;
use crate::reads_at::ReadsAt;
use rules::RuleFile;
use std::path::{Path, PathBuf};

#[test]
fn git_reads_cases() {
    let rows: &[(&str, &[&str], &[&str])] = &[
        (
            "", &["/home/.config/git/config", "/home/.gitconfig", "/repo/.git/config"],
            &["/home/.config/git/config", "/home/.gitconfig", "/repo/.git/config"],
        ),
        (
            "GIT_CONFIG_GLOBAL", &["/other", "/home/.gitconfig"],
            &["/other"],
        ),
        (
            "XDG_CONFIG_HOME", &["/other/git/config", "/home/.config/git/config"],
            &["/other/git/config"],
        ),
    ];
    for &(variable, present, want) in rows {
        let text = "version = 1\n[[rule]]\nid = \"a\"\nengine = \"git\"\ncheck = \"test_ratio\"\nfix = \"f\"\n";
        let rule = &RuleFile::parse(text, Path::new(".")).unwrap().rules[0];
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files: &[],
            read: &|path| present.iter().any(|p| path == Path::new(p)).then(String::new),
            fs: &ports_fakes::FakeFiles::new(),
            env: &|key| match key {
                crate::HOME_VAR => Some("/home".into()),
                _ if key == variable => Some("/other".into()),
                _ => None,
            },
        };
        assert_eq!(git_reads(rule, &at), want.iter().map(PathBuf::from).collect::<Vec<_>>(), "{present:?}");
    }
}
