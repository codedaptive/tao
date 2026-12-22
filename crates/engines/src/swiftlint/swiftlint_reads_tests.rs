// codechi:test zut
use super::swiftlint_reads;
use crate::reads_at::ReadsAt;
use rules::{RelPath, RuleFile};
use std::path::{Path, PathBuf};

#[test]
fn swiftlint_reads_cases() {
    let rows: &[(&str, &[&str], &[&str])] = &[
        (
            "", &["/repo/.swiftlint.yml", "/repo/pkg/.swiftlint.yml", "/repo/pkg/src/.swiftlint.yml", "/repo/pkg/src/sub/.swiftlint.yml"],
            &["/repo/pkg/.swiftlint.yml", "/repo/pkg/src/sub/.swiftlint.yml"],
        ),
        (
            "", &["/repo/.swiftlint.yml", "/repo/pkg/src/.swiftlint.yml"],
            &["/repo/pkg/src/.swiftlint.yml"],
        ),
        (
            "params = { max_lines = 100 }", &["/repo/pkg/.swiftlint.yml", "/repo/pkg/src/.swiftlint.yml"],
            &["/repo/pkg/.swiftlint.yml"],
        ),
        (
            "params = { max_lines = 100 }", &["/repo/pkg/src/.swiftlint.yml"],
            &[],
        ),
        (
            "config = \"own.yml\"",
            &["/repo/pkg/own.yml", "/repo/pkg/.swiftlint.yml", "/repo/pkg/src/.swiftlint.yml"],
            &[],
        ),
        (
            "config = \"own.yml\"\nparams = { max_lines = 100 }",
            &["/repo/pkg/own.yml", "/repo/pkg/.swiftlint.yml", "/repo/pkg/src/.swiftlint.yml"],
            &[],
        ),
    ];
    for &(extra, present, want) in rows {
        let text = format!("version = 1\n[[rule]]\nid = \"a\"\nengine = \"swiftlint\"\ncheck = \"file_length\"\nfix = \"f\"\n{extra}");
        let rule = &RuleFile::parse(&text, Path::new(".")).unwrap().rules[0];
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files: &[RelPath::new("src/sub/a.swift")],
            read: &|path| present.iter().any(|p| path == Path::new(p)).then(String::new),
            fs: &ports_fakes::FakeFiles::new(),
            env: &|_| None,
        };
        assert_eq!(swiftlint_reads(rule, &at), want.iter().map(PathBuf::from).collect::<Vec<_>>(), "{present:?}");
    }
}
