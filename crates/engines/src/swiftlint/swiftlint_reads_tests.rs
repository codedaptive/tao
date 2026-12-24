// codechi:test zut
use super::swiftlint_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{RelPath, RuleFile};
use std::path::{Path, PathBuf};

#[test]
fn swiftlint_reads_cases() {
    let rows: &[(&str, &str, &[&str], &[&str])] = &[
        (
            "", "src/sub/a.swift", &["/repo/.swiftlint.yml", "/repo/pkg/.swiftlint.yml", "/repo/pkg/src/.swiftlint.yml", "/repo/pkg/src/sub/.swiftlint.yml"],
            &["/repo/pkg/.swiftlint.yml", "/repo/pkg/src/.swiftlint.yml", "/repo/pkg/src/sub/.swiftlint.yml"],
        ),
        (
            "", "Sub/Deep/a.swift", &["/repo/pkg/Sub/.swiftlint.yml", "/repo/pkg/Sub/Deep/.swiftlint.yml"],
            &["/repo/pkg/Sub/.swiftlint.yml", "/repo/pkg/Sub/Deep/.swiftlint.yml"],
        ),
        (
            "", "src/sub/a.swift", &["/repo/.swiftlint.yml", "/repo/pkg/src/.swiftlint.yml"],
            &["/repo/pkg/src/.swiftlint.yml"],
        ),
        (
            "params = { max_lines = 100 }", "src/sub/a.swift", &["/repo/pkg/.swiftlint.yml", "/repo/pkg/src/.swiftlint.yml"],
            &["/repo/pkg/.swiftlint.yml"],
        ),
        (
            "params = { max_lines = 100 }", "src/sub/a.swift", &["/repo/pkg/src/.swiftlint.yml"],
            &[],
        ),
        (
            "config = \"own.yml\"", "src/sub/a.swift",
            &["/repo/pkg/own.yml", "/repo/pkg/.swiftlint.yml", "/repo/pkg/src/.swiftlint.yml"],
            &[],
        ),
        (
            "config = \"own.yml\"\nparams = { max_lines = 100 }", "src/sub/a.swift",
            &["/repo/pkg/own.yml", "/repo/pkg/.swiftlint.yml", "/repo/pkg/src/.swiftlint.yml"],
            &[],
        ),
    ];
    let mut failed = Vec::new();
    for &(extra, source, present, want) in rows {
        let text = format!("version = 1\n[[rule]]\nid = \"a\"\nengine = \"swiftlint\"\ncheck = \"file_length\"\nfix = \"f\"\n{extra}");
        let rule = &RuleFile::parse(&text, Path::new(".")).unwrap().rules[0];
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files: &[RelPath::new(source)],
            fs: &present.iter().fold(FakeFiles::new(), |fs, path| fs.with_file(path, "")),
            env: &|_| None,
        };
        let got = swiftlint_reads(rule, &at);
        let expected = want.iter().map(PathBuf::from).collect::<Vec<_>>();
        if got != expected {
            eprintln!("{source} {extra:?} {present:?}: got {got:?}, expected {expected:?}");
            failed.push((source, extra, present));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
