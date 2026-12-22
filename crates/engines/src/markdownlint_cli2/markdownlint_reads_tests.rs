// codechi:test zut
use super::markdownlint_reads;
use crate::reads_at::ReadsAt;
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
    for &(config, present, expected) in rows {
        let mut rule = Rule::new("r", Engine::Markdownlint, "MD013");
        rule.config = config.map(String::from);
        let at = ReadsAt {
            folder: Path::new("/r/app"), top: Path::new("/r"),
            files: &[RelPath::new("a.md"), RelPath::new("sub/b.md")],
            read: &|path| present.iter().any(|file| Path::new(file) == path).then(String::new),
            fs: &ports_fakes::FakeFiles::new(),
            env: &|_| None,
        };
        assert_eq!(markdownlint_reads(&rule, &at), expected.iter().map(PathBuf::from).collect::<Vec<_>>(), "{present:?}");
    }
}
