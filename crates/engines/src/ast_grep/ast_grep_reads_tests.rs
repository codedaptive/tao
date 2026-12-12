use super::ast_grep_reads;
use crate::reads_at::ReadsAt;
use rules::RuleFile;
use std::path::{Path, PathBuf};

#[test]
fn ast_grep_reads_cases() {
    let rows: &[(&[&str], &[&str])] = &[
        (
            &["/sgconfig.yaml"],
            &["/sgconfig.yaml"],
        ),
        (
            &["/repo/pkg/sgconfig.yml", "/repo/pkg/sgconfig.yaml", "/repo/sgconfig.yml"],
            &["/repo/pkg/sgconfig.yml"],
        ),
        (
            &[],
            &[],
        ),
    ];
    for &(present, want) in rows {
        let text = "version = 1\n[[rule]]\nid = \"a\"\nengine = \"ast-grep\"\ncheck = \"rule.yml\"\nfix = \"f\"\n";
        let rule = &RuleFile::parse(text, Path::new(".")).unwrap().rules[0];
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files: &[],
            given: &[],
            read: &|path| present.iter().any(|p| path == Path::new(p)).then(String::new),
            env: &|_| None,
        };
        assert_eq!(ast_grep_reads(rule, &at), want.iter().map(PathBuf::from).collect::<Vec<_>>(), "{present:?}");
    }
}
