// codechi:test zut
use super::actionlint_reads;
use crate::reads_at::ReadsAt;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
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
    let cases = rows.iter().map(|&row| ("config", FakeFiles::new(), row));
    let unreadable = FakeFiles::new().with_file("/r/.github/actionlint.yaml", "")
        .with_failing_call(FilesOp::ReadBytes, 1, FileError::Outside);
    let yml: &[&str] = &["/r/.github/actionlint.yml"];
    for (name, mut files, (config, directory, present, expected)) in cases.chain([
        ("unreadable yaml", unreadable, (None, None, yml, &["/r/.github/actionlint.yml"][..])),
    ]) {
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
        assert_eq!(actionlint_reads(&rule, &at), expected.iter().map(PathBuf::from).collect::<Vec<_>>(), "{name}: {directory:?} {present:?}");
    }
}
