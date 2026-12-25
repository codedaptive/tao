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
    let cases = rows.iter().map(|&(config, present, paths)| (config, present, FakeFiles::new(), Ok(paths)));
    for (config, present, files, expected) in cases.chain([(
        None, &["/r/app/.hadolint.yml"][..], FakeFiles::new().with_file("/r/app/.hadolint.yaml", b"\xff\xfe"),
        Err("/r/app/.hadolint.yaml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
    )]) {
        let mut rule = Rule::new("r", Engine::Hadolint, "DL3008");
        rule.config = config.map(String::from);
        let at = ReadsAt {
            folder: Path::new("/r/app"), top: Path::new("/r"),
            files: &[],
            fs: &present.iter().fold(files, |fs, path| fs.with_file(path, "")),
            env: &|_| None,
        };
        let want = expected.map(|paths| paths.iter().map(PathBuf::from).collect::<Vec<_>>()).map_err(String::from);
        let got = hadolint_reads(&rule, &at).map_err(|why| why.replace('\\', "/"));
        assert_eq!(got, want, "{config:?} {present:?}");
    }
}
