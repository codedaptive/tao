// codechi:test zut
use super::actionlint_reads;
use crate::reads_at::ReadsAt;
use rules::{Engine, Rule};
use std::path::{Path, PathBuf};

#[test]
fn actionlint_reads_lists_applicable_configs() {
    let rows: &[(Option<&str>, &[&str], &[&str])] = &[
        (None, &["/r/app/.github/actionlint.yaml"], &[]),
        (None, &["/r/.github/actionlint.yml"], &["/r/.github/actionlint.yml"]),
        (None, &["/r/.github/actionlint.yaml", "/r/.github/actionlint.yml"], &["/r/.github/actionlint.yaml"]),
        (Some("own"), &["/r/.github/actionlint.yaml", "/r/app/own"], &["/r/app/own"]),
        (Some("own"), &["/r/.github/actionlint.yaml"], &[]),
    ];
    for &(config, present, expected) in rows {
        let mut rule = Rule::new("r", Engine::Actionlint, "expression");
        rule.config = config.map(String::from);
        let at = ReadsAt {
            folder: Path::new("/r/app"), top: Path::new("/r"),
            files: &[],
            read: &|path| present.iter().any(|file| Path::new(file) == path).then(String::new),
            fs: &ports_fakes::FakeFiles::new(),
            env: &|_| None,
        };
        assert_eq!(actionlint_reads(&rule, &at), expected.iter().map(PathBuf::from).collect::<Vec<_>>(), "{present:?}");
    }
}
