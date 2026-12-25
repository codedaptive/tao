// codechi:test zut
use super::markdownlint_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{Engine, RelPath, Rule};
use std::path::{Path, PathBuf};

#[test]
fn markdownlint_reads_lists_applicable_configs() {
    let rows: &[(Option<&str>, &[&str], &[&str])] = &[
        (None, &["/r/.markdownlint.yaml"], &[]),
        (None, &["/r/app/.markdownlint.json"], &["/r/app/.markdownlint.json"]),
        (
            None,
            &["/r/app/.markdownlint.json", "/r/app/sub/.markdownlint.yml", "/r/app/other/.markdownlint.yaml"],
            &["/r/app/.markdownlint.json", "/r/app/sub/.markdownlint.yml"],
        ),
        (Some("own"), &["/r/app/.markdownlint.json"], &[]),
    ];
    let cases = rows.iter().map(|&(config, present, paths)| (config, present, FakeFiles::new(), Ok(paths)));
    for (config, present, files, expected) in cases.chain([(
        None, &["/r/app/.markdownlint.json"][..], FakeFiles::new().with_file("/r/app/sub/.markdownlint.yml", b"\xff\xfe"),
        Err("/r/app/sub/.markdownlint.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
    )]) {
        let mut rule = Rule::new("r", Engine::Markdownlint, "MD013");
        rule.config = config.map(String::from);
        let at = ReadsAt {
            folder: Path::new("/r/app"), top: Path::new("/r"),
            files: &[RelPath::new("a.md"), RelPath::new("sub/b.md")],
            fs: &present.iter().fold(files, |fs, path| fs.with_file(path, "")),
            env: &|_| None,
        };
        let want = expected.map(|paths| paths.iter().map(PathBuf::from).collect::<Vec<_>>()).map_err(String::from);
        let got = markdownlint_reads(&rule, &at).map_err(|why| why.replace('\\', "/"));
        assert_eq!(got, want, "{config:?} {present:?}");
    }
}
