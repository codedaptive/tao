// codechi:test zut
use super::git_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::RuleFile;
use std::path::{Path, PathBuf};

#[test]
fn git_reads_cases() {
    let home = (crate::HOME_VAR, "/home");
    let system = ("GIT_CONFIG_SYSTEM", "system");
    let system_file = ("/repo/pkg/system", "");
    let repo = ("/repo/.git/config", "");
    let user = ("/home/.gitconfig", "");
    let xdg = ("/home/.config/git/config", "");
    let rows: &[(&[(&str, &str)], &[(&str, &str)], &[&str])] = &[
        (&[home], &[xdg, user, repo], &["/home/.config/git/config", "/home/.gitconfig", "/repo/.git/config"]),
        (
            &[home],
            &[("/etc/gitconfig", ""), xdg, user, repo],
            &["/etc/gitconfig", "/home/.config/git/config", "/home/.gitconfig", "/repo/.git/config"],
        ),
        (&[home, ("GIT_CONFIG_GLOBAL", "/other")], &[("/other", ""), user], &["/other"]),
        (&[home, ("XDG_CONFIG_HOME", "/other")], &[("/other/git/config", ""), xdg], &["/other/git/config"]),
        (
            &[system],
            &[system_file, user, xdg, ("/repo/pkg/.gitconfig", ""), ("/repo/pkg/.config/git/config", ""), repo],
            &["/repo/pkg/system", "/repo/.git/config"],
        ),
        (&[system, ("GIT_CONFIG_NOSYSTEM", "1")], &[system_file], &[]),
        (&[system, ("GIT_CONFIG_NOSYSTEM", "true")], &[system_file], &[]),
        (&[system, ("GIT_CONFIG_NOSYSTEM", "yes")], &[system_file], &[]),
        (&[system, ("GIT_CONFIG_NOSYSTEM", "on")], &[system_file], &[]),
        (&[home, ("XDG_CONFIG_HOME", "")], &[xdg, user], &["/home/.config/git/config", "/home/.gitconfig"]),
        (&[], &[("/repo/.git", "gitdir: meta\n"), ("/repo/meta/config", "")], &["/repo/meta/config"]),
        (
            &[], &[("/repo/.git/commondir", "shared\n"), repo, ("/repo/.git/shared/config", "")],
            &["/repo/.git/shared/config"],
        ),
    ];
    for &(env, present, want) in rows {
        let text = "version = 1\n[[rule]]\nid = \"a\"\nengine = \"git\"\ncheck = \"test_ratio\"\nfix = \"f\"\n";
        let rule = &RuleFile::parse(text, Path::new(".")).unwrap().rules[0];
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files: &[],
            fs: &present.iter().fold(FakeFiles::new(), |fs, &(path, text)| fs.with_file(path, text)),
            env: &|key| env.iter().find_map(|&(name, value)| (name == key).then(|| value.to_string())),
        };
        assert_eq!(git_reads(rule, &at), want.iter().map(PathBuf::from).collect::<Vec<_>>(), "{env:?} {present:?}");
    }
}
