// codechi:test zut
use super::hadolint_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{Engine, Rule};
use std::path::{Path, PathBuf};

#[test]
fn hadolint_reads_lists_applicable_configs() {
    let rows: &[(Option<&str>, &[&str], &[&str])] = &[
        (None, &["/r/.hadolint.yaml"], &[]),
        (None, &["/r/app/.hadolint.yml"], &["/r/app/.hadolint.yml"]),
        (None, &["/r/app/.hadolint.yaml", "/r/app/.hadolint.yml"], &["/r/app/.hadolint.yaml"]),
        (Some("own"), &["/r/app/.hadolint.yaml", "/r/app/own"], &["/r/app/own"]),
        (Some("own"), &["/r/app/.hadolint.yaml"], &[]),
    ];
    for &(config, present, expected) in rows {
        let mut rule = Rule::new("r", Engine::Hadolint, "DL3008");
        rule.config = config.map(String::from);
        let at = ReadsAt {
            folder: Path::new("/r/app"), top: Path::new("/r"),
            files: &[],
            fs: &present.iter().fold(FakeFiles::new(), |fs, path| fs.with_file(path, "")),
            env: &|_| None,
        };
        assert_eq!(hadolint_reads(&rule, &at), expected.iter().map(PathBuf::from).collect::<Vec<_>>(), "{present:?}");
    }
}
