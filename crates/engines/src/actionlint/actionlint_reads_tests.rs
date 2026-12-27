// codechi:test zut
use super::actionlint_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{Engine, Rule};
use std::path::{Path, PathBuf};

#[test]
fn actionlint_reads_lists_applicable_configs() {
    let rows: &[(Option<&str>, Option<&str>, &[&str], &[&str])] = &[
        (None, None, &["/r/app/.github/actionlint.yaml"], &[]),
        (None, None, &["/r/.github/actionlint.yml"], &["/r/.github/actionlint.yml"]),
        (None, None, &["/r/.github/actionlint.yaml", "/r/.github/actionlint.yml"], &["/r/.github/actionlint.yaml"]),
        (Some("own"), None, &["/r/.github/actionlint.yaml", "/r/app/own"], &["/r/app/own"]),
        (Some("own"), None, &["/r/.github/actionlint.yaml"], &[]),
        (None, Some("/r/.github/actionlint.yaml"), &["/r/.github/actionlint.yml"], &["/r/.github/actionlint.yml"]),
    ];
    let cases = rows.iter().map(|&(config, directory, present, paths)| {
        ("config", FakeFiles::new(), config, directory, present, Ok(paths))
    });
    for (name, mut files, config, directory, present, expected) in cases.chain([(
        "unreadable yaml", FakeFiles::new().with_file("/r/.github/actionlint.yaml", b"\xff\xfe"),
        None, None, &["/r/.github/actionlint.yml"][..],
        Err("/r/.github/actionlint.yaml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
    )]) {
        if let Some(path) = directory { files = files.with_folder(path); }
        for path in present { files = files.with_file(path, ""); }
        let mut rule = Rule::new("r", Engine::Actionlint, "expression");
        rule.config = config.map(String::from);
        let at = ReadsAt {
            folder: Path::new("/r/app"), top: Path::new("/r"),
            files: &[],
            fs: &files,
            env: &|_| None,
        };
        let want = expected.map(|paths| paths.iter().map(PathBuf::from).collect::<Vec<_>>()).map_err(String::from);
        let got = actionlint_reads(&rule, &at).map_err(|why| why.replace('\\', "/"));
        assert_eq!(got, want, "{name}: {directory:?} {present:?}");
    }
}

#[test]
fn actionlint_reads_explicit_config_nested_unreadable() {
    let mut rule = Rule::new("r", Engine::Actionlint, "expression");
    rule.config = Some("a/b/own.yml".into());
    let at = ReadsAt {
        folder: Path::new("/h/r/app"), top: Path::new("/h/r"), files: &[],
        fs: &FakeFiles::new().with_file("/h/r/app/a/b/own.yml", b"\xff\xfe"), env: &|_| None,
    };
    let expected = if cfg!(windows) {
        r"/h/r/app\a\b\own.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/h/r/app/a/b/own.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(actionlint_reads(&rule, &at), Err(expected.into()));
}
