// codechi:test zut
use super::phpstan_reads;
use crate::reads_at::ReadsAt;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use rules::{Engine, Rule};
use std::path::{Path, PathBuf};

#[test]
fn phpstan_reads_lists_applicable_configs() {
    let rows: &[(Option<&str>, &[&str], &[&str])] = &[
        (None, &["/r/phpstan.neon"], &[]),
        (None, &["/r/app/phpstan.dist.neon"], &["/r/app/phpstan.dist.neon"]),
        (None, &["/r/app/.phpstan.neon", "/r/app/phpstan.dist.neon"], &["/r/app/.phpstan.neon"]),
        (Some("own"), &["/r/app/.phpstan.neon", "/r/app/own"], &["/r/app/own"]),
        (Some("own"), &["/r/app/.phpstan.neon"], &[]),
        (Some("folder"), &[], &[]),
    ];
    let cases = rows.iter().map(|&(config, present, paths)| (config, present, Ok(paths)));
    for (config, present, expected) in cases.chain([(
        Some("unreadable"), &["/r/app/unreadable"][..],
        Err("/r/app/unreadable: cctao cannot read it: denied; exceptions go in the rule file"),
    )]) {
        let mut rule = Rule::new("r", Engine::Phpstan, "5");
        rule.config = config.map(String::from);
        let mut fs = present.iter().fold(FakeFiles::new().with_folder("/r/app/folder"), |fs, path| fs.with_file(path, ""));
        if config == Some("unreadable") {
            fs = fs.with_failing_call(FilesOp::ReadText, 1, FileError::Other("denied".into()));
        }
        let at = ReadsAt {
            folder: Path::new("/r/app"), top: Path::new("/r"),
            files: &[],
            fs: &fs,
            env: &|_| None,
        };
        let want = expected.map(|paths| paths.iter().map(PathBuf::from).collect::<Vec<_>>()).map_err(String::from);
        let got = phpstan_reads(&rule, &at).map_err(|why| why.replace('\\', "/"));
        assert_eq!(got, want, "{present:?}");
    }
}

#[test]
fn phpstan_reads_explicit_config_nested_unreadable() {
    let mut rule = Rule::new("r", Engine::Phpstan, "5");
    rule.config = Some("a/b/own.neon".into());
    let at = ReadsAt {
        folder: Path::new("/h/r/app"), top: Path::new("/h/r"), files: &[],
        fs: &FakeFiles::new().with_file("/h/r/app/a/b/own.neon", b"\xff\xfe"), env: &|_| None,
    };
    let expected = if cfg!(windows) {
        r"/h/r/app\a\b\own.neon: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/h/r/app/a/b/own.neon: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(phpstan_reads(&rule, &at), Err(expected.into()));
}
