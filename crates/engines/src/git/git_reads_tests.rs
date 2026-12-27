// codechi:test zut
use super::git_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{Engine, Rule, RuleFile};
use std::path::{Path, PathBuf};

const NOT_TEXT: &str = "not text";

type Row<'a> = (&'a [(&'a str, &'a str)], &'a [(&'a str, &'a str)], Result<&'a [&'a str], &'a str>);

#[test]
fn git_reads_cases() {
    let home = (crate::HOME_VAR, "/home");
    let system = ("GIT_CONFIG_SYSTEM", "system");
    let system_file = ("/repo/pkg/system", "");
    let repo = ("/repo/.git/config", "");
    let user = ("/home/.gitconfig", "");
    let xdg = ("/home/.config/git/config", "");
    let rows: &[Row] = &[
        (&[home], &[xdg, user, repo], Ok(&["/home/.config/git/config", "/home/.gitconfig", "/repo/.git/config"])),
        (
            &[home],
            &[("/etc/gitconfig", ""), xdg, user, repo],
            Ok(&["/etc/gitconfig", "/home/.config/git/config", "/home/.gitconfig", "/repo/.git/config"]),
        ),
        (&[home, ("GIT_CONFIG_GLOBAL", "/other")], &[("/other", ""), user], Ok(&["/other"])),
        (&[home, ("XDG_CONFIG_HOME", "/other")], &[("/other/git/config", ""), xdg], Ok(&["/other/git/config"])),
        (
            &[system],
            &[system_file, user, xdg, ("/repo/pkg/.gitconfig", ""), ("/repo/pkg/.config/git/config", ""), repo],
            Ok(&["/repo/pkg/system", "/repo/.git/config"]),
        ),
        (&[system, ("GIT_CONFIG_NOSYSTEM", "1")], &[system_file], Ok(&[])),
        (&[system, ("GIT_CONFIG_NOSYSTEM", "true")], &[system_file], Ok(&[])),
        (&[system, ("GIT_CONFIG_NOSYSTEM", "yes")], &[system_file], Ok(&[])),
        (&[system, ("GIT_CONFIG_NOSYSTEM", "on")], &[system_file], Ok(&[])),
        (&[home, ("XDG_CONFIG_HOME", "")], &[xdg, user], Ok(&["/home/.config/git/config", "/home/.gitconfig"])),
        (&[], &[("/repo/.git", "gitdir: meta\n"), ("/repo/meta/config", "")], Ok(&["/repo/meta/config"])),
        (
            &[], &[("/repo/.git/commondir", "shared\n"), repo, ("/repo/.git/shared/config", "")],
            Ok(&["/repo/.git/shared/config"]),
        ),
        (
            &[home], &[("/home/.gitconfig", NOT_TEXT), repo],
            Err("/home/.gitconfig: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
        ),
        (
            &[], &[("/repo/.git", NOT_TEXT)],
            Err("/repo/.git: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
        ),
        (
            &[], &[("/repo/.git/commondir", NOT_TEXT), repo],
            Err("/repo/.git/commondir: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
        ),
    ];
    for &(env, present, want) in rows {
        let text = "version = 1\n[[rule]]\nid = \"a\"\nengine = \"git\"\ncheck = \"test_ratio\"\nfix = \"f\"\n";
        let rule = &RuleFile::parse(text, Path::new(".")).unwrap().rules[0];
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files: &[],
            fs: &present.iter().fold(FakeFiles::new(), |fs, &(path, text)| {
                fs.with_file(path, if text == NOT_TEXT { b"\xff\xfe".as_slice() } else { text.as_bytes() })
            }),
            env: &|key| env.iter().find_map(|&(name, value)| (name == key).then(|| value.to_string())),
        };
        let want = want.map(|paths| paths.iter().map(PathBuf::from).collect::<Vec<_>>()).map_err(String::from);
        assert_eq!(git_reads(rule, &at).map_err(|why| why.replace('\\', "/")), want, "{env:?} {present:?}");
    }
    if cfg!(windows) {
        let text = |paths: &[PathBuf]| paths.iter().map(|path| path.to_string_lossy().into_owned()).collect::<Vec<_>>();
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[],
            fs: &FakeFiles::new().with_file("/home/.config/git/config", ""),
            env: &|key| (key == crate::HOME_VAR).then(|| "/home".into()),
        };
        assert_eq!(
            git_reads(&Rule::new("a", Engine::Git, "test_ratio"), &at).map(|paths| text(&paths)),
            Ok(text(&[Path::new("/home").join(".config").join("git").join("config")])),
            "Windows separators: home .config/git/config, git_reads.rs:19-20"
        );
    }
}

#[test]
fn git_reads_global_nested_unreadable() {
    let rule = rules::Rule::new("r", rules::Engine::Git, "test_ratio");
    let at = ReadsAt {
        folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[],
        fs: &FakeFiles::new().with_file("/repo/pkg/cfg/git/own", b"\xff\xfe"),
        env: &|key| (key == "GIT_CONFIG_GLOBAL").then(|| "cfg/git/own".into()),
    };
    let expected = if cfg!(windows) {
        r"/repo/pkg\cfg\git\own: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/repo/pkg/cfg/git/own: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(git_reads(&rule, &at), Err(expected.into()));
}
