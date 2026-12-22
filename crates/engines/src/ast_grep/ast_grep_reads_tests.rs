// codechi:test zut
use super::ast_grep_reads;
use crate::reads_at::ReadsAt;
use rules::RuleFile;
use std::path::{Path, PathBuf};

#[test]
fn ast_grep_reads_cases() {
    let resolve = r#"params = { resolve = "ccting.json" }"#;
    let rows: &[(&str, &[&str], &[&str])] = &[
        ("", &["/repo/pkg/sgconfig.yaml", "/repo/sgconfig.yml"], &["/repo/pkg/sgconfig.yaml"]),
        (resolve, &["/repo/pkg/ccting.json"], &["/repo/pkg/ccting.json"]),
        (resolve, &["/repo/ccting.json"], &[]),
        (resolve, &["/sgconfig.yaml", "/repo/pkg/ccting.json"], &["/sgconfig.yaml", "/repo/pkg/ccting.json"]),
        ("params = { resolve = 3 }", &["/repo/pkg/3"], &[]),
        (
            "",
            &["/sgconfig.yaml"],
            &["/sgconfig.yaml"],
        ),
        (
            "",
            &["/repo/pkg/sgconfig.yml", "/repo/pkg/sgconfig.yaml", "/repo/sgconfig.yml"],
            &["/repo/pkg/sgconfig.yml"],
        ),
        (
            "",
            &[],
            &[],
        ),
    ];
    for &(params, present, want) in rows {
        let text = "version = 1\n[[rule]]\nid = \"a\"\nengine = \"ast-grep\"\ncheck = \"rule.yml\"\nfix = \"f\"\n";
        let rule = &RuleFile::parse(&format!("{text}{params}"), Path::new(".")).unwrap().rules[0];
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files: &[],
            read: &|path| present.iter().any(|p| path == Path::new(p)).then(String::new),
            fs: &ports_fakes::FakeFiles::new(),
            env: &|_| None,
        };
        assert_eq!(ast_grep_reads(rule, &at), want.iter().map(PathBuf::from).collect::<Vec<_>>(), "{present:?}");
    }
}
