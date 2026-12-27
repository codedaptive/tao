// codechi:test zut
use super::eslint_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{Engine, RelPath, Rule};
use std::path::{Path, PathBuf};

#[test]
fn eslint_reads_lists_applicable_configs() {
    let rows: &[(Option<&str>, &[&str], &[&str])] = &[
        (None, &[], &[]),
        (Some("missing.js"), &["/h/r/app/eslint.config.js"], &[]),
        (None, &["/h/eslint.config.mjs", "/h/eslint.config.js"], &["/h/eslint.config.js"]),
        (None, &["/h/eslint.config.cjs", "/h/eslint.config.mjs"], &["/h/eslint.config.mjs"]),
        (None, &["/h/eslint.config.ts", "/h/eslint.config.cjs"], &["/h/eslint.config.cjs"]),
        (None, &["/h/eslint.config.mts", "/h/eslint.config.ts"], &["/h/eslint.config.ts"]),
        (None, &["/h/eslint.config.cts", "/h/eslint.config.mts"], &["/h/eslint.config.mts"]),
        (None, &["/h/eslint.config.cts"], &["/h/eslint.config.cts"]),
        (None, &["/h/eslint.config.mjs", "/h/r/app/sub/eslint.config.cts", "/h/r/app/sub/eslint.config.js"],
            &["/h/eslint.config.mjs", "/h/r/app/sub/eslint.config.js"]),
        (None, &["/h/r/eslint.config.ts", "/h/r/app/eslint.config.mts"], &["/h/r/app/eslint.config.mts"]),
        (Some("own.js"), &["/h/r/app/own.js", "/h/r/app/eslint.config.js"], &["/h/r/app/own.js"]),
        (None, &["/h/r/app/eslint-suppressions.json"], &["/h/r/app/eslint-suppressions.json"]),
    ];
    let cases = rows.iter().map(|&(config, present, paths)| ("config", FakeFiles::new(), config, present, Ok(paths)));
    for (name, files, config, present, expected) in cases.chain([(
        "unreadable explicit config", FakeFiles::new().with_file("/h/r/app/own.js", b"\xff\xfe"),
        Some("own.js"), &["/h/r/app/eslint.config.js"][..],
        Err("/h/r/app/own.js: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
    )]) {
        let mut rule = Rule::new("r", Engine::Eslint, "no-debugger");
        rule.config = config.map(String::from);
        let at = ReadsAt {
            folder: Path::new("/h/r/app"), top: Path::new("/h/r"),
            files: &[RelPath::new("a.js"), RelPath::new("sub/b.js")],
            fs: &present.iter().fold(files, |fs, path| fs.with_file(path, "")),
            env: &|key| match key {
                "HOME" => Some("/h".into()),
                "XDG_CONFIG_HOME" => Some("/x".into()),
                _ => None,
            },
        };
        let want = expected.map(|paths| paths.iter().map(PathBuf::from).collect::<Vec<_>>()).map_err(String::from);
        let got = eslint_reads(&rule, &at).map_err(|why| why.replace('\\', "/"));
        assert_eq!(got, want, "{name}: {present:?}");
    }
}

#[test]
fn eslint_reads_explicit_config_nested_unreadable() {
    let mut rule = Rule::new("r", Engine::Eslint, "no-debugger");
    rule.config = Some("a/b/own.js".into());
    let at = ReadsAt {
        folder: Path::new("/h/r/app"), top: Path::new("/h/r"), files: &[],
        fs: &FakeFiles::new().with_file("/h/r/app/a/b/own.js", b"\xff\xfe"), env: &|_| None,
    };
    let expected = if cfg!(windows) {
        r"/h/r/app\a\b\own.js: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/h/r/app/a/b/own.js: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(eslint_reads(&rule, &at), Err(expected.into()));
}

#[test]
fn eslint_reads_discovered_config_nested_unreadable() {
    let rule = Rule::new("r", Engine::Eslint, "no-debugger");
    let at = ReadsAt {
        folder: Path::new("/h/r/app"), top: Path::new("/h/r"), files: &[RelPath::new("a/b/c.js")],
        fs: &FakeFiles::new().with_file("/h/r/app/a/b/eslint.config.js", b"\xff\xfe"), env: &|_| None,
    };
    let expected = if cfg!(windows) {
        r"/h/r/app\a\b\eslint.config.js: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/h/r/app/a/b/eslint.config.js: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(eslint_reads(&rule, &at), Err(expected.into()));
}
