// codechi:test zut
use super::golangci_lint_reads;
use crate::reads_at::ReadsAt;
use rules::{RelPath, RuleFile};
use std::path::{Path, PathBuf};

#[test]
fn golangci_lint_reads_cases() {
    let rows: &[(&str, &[&str], &[&str])] = &[
        (
            "", &["/home/.golangci.json"],
            &["/home/.golangci.json"],
        ),
        (
            "", &["/repo/.golangci.toml", "/repo/pkg/src/.golangci.yml"],
            &["/repo/.golangci.toml"],
        ),
        (
            "", &["/repo/.golangci.toml", "/repo/pkg/src/.golangci.yaml"],
            &["/repo/.golangci.toml"],
        ),
        (
            "", &["/repo/pkg/.golangci.yml", "/repo/pkg/src/.golangci.yaml"],
            &["/repo/pkg/.golangci.yml"],
        ),
        (
            "", &["/repo/pkg/.golangci.yml", "/repo/pkg/.golangci.json"],
            &["/repo/pkg/.golangci.json"],
        ),
        (
            "", &["/repo/.golangci.yml", "/repo/pkg/.golangci.toml"],
            &["/repo/pkg/.golangci.toml"],
        ),
        (
            "", &["/home/.golangci.json", "/repo/.golangci.yaml"],
            &["/repo/.golangci.yaml"],
        ),
        (
            "config = \"own.yml\"", &["/repo/pkg/.golangci.yml"],
            &[],
        ),
    ];
    for &(extra, present, want) in rows {
        let text = format!("version = 1\n[[rule]]\nid = \"a\"\nengine = \"golangci-lint\"\ncheck = \"govet\"\nfix = \"f\"\n{extra}");
        let rule = &RuleFile::parse(&text, Path::new(".")).unwrap().rules[0];
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files: &[RelPath::new("src/a.go")],
            read: &|path| present.iter().any(|p| path == Path::new(p)).then(String::new),
            fs: &ports_fakes::FakeFiles::new(),
            env: &|key| (key == crate::HOME_VAR && present.contains(&"/home/.golangci.json")).then(|| "/home".into()),
        };
        assert_eq!(golangci_lint_reads(rule, &at), want.iter().map(PathBuf::from).collect::<Vec<_>>(), "{present:?}");
    }
}
