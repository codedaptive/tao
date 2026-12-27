// codechi:test zut
use super::markdownlint_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{Engine, RelPath, Rule};
use std::path::{Path, PathBuf};

#[test]
fn markdownlint_reads_lists_applicable_configs() {
    let rows: &[(&[&str], &[&str])] = &[
        (&["/r/.markdownlint.yaml"], &[]),
        (&["/r/app/.markdownlint.json"], &["/r/app/.markdownlint.json"]),
        (
            &["/r/app/.markdownlint.json", "/r/app/sub/.markdownlint.yml", "/r/app/other/.markdownlint.yaml"],
            &["/r/app/.markdownlint.json", "/r/app/sub/.markdownlint.yml"],
        ),
    ];
    let cases = rows.iter().map(|&(present, paths)| (present, FakeFiles::new(), Ok(paths)));
    for (present, files, expected) in cases.chain([(
        &["/r/app/.markdownlint.json"][..], FakeFiles::new().with_file("/r/app/sub/.markdownlint.yml", b"\xff\xfe"),
        Err("/r/app/sub/.markdownlint.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
    )]) {
        let rule = Rule::new("r", Engine::Markdownlint, "MD013");
        let at = ReadsAt {
            folder: Path::new("/r/app"), top: Path::new("/r"),
            files: &[RelPath::new("a.md"), RelPath::new("sub/b.md")],
            fs: &present.iter().fold(files, |fs, path| fs.with_file(path, "")),
            env: &|_| None,
        };
        let want = expected.map(|paths| paths.iter().map(PathBuf::from).collect::<Vec<_>>()).map_err(String::from);
        let got = markdownlint_reads(&rule, &at).map_err(|why| why.replace('\\', "/"));
        assert_eq!(got, want, "{present:?}");
    }
}

#[test]
fn markdownlint_reads_nested_unreadable() {
    let at = ReadsAt {
        folder: Path::new("/r/app"), top: Path::new("/r"),
        files: &[RelPath::new("a/b/c.md")],
        fs: &FakeFiles::new().with_file("/r/app/a/b/.markdownlint.json", b"\xff\xfe"),
        env: &|_| None,
    };
    let expected = if cfg!(windows) {
        r"/r/app\a\b\.markdownlint.json: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/r/app/a/b/.markdownlint.json: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(markdownlint_reads(&Rule::new("r", Engine::Markdownlint, "MD013"), &at), Err(expected.into()));
}
