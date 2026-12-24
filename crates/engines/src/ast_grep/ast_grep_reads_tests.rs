// codechi:test zut
use super::ast_grep_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::RuleFile;
use std::path::{Path, PathBuf};

#[test]
fn ast_grep_reads_cases() {
    let resolve = r#"params = { resolve = "ccting.json" }"#;
    let root = Path::new(if cfg!(windows) { r"C:\" } else { "/" });
    let top = root.join("repo");
    let folder = top.join("pkg");
    let rows: &[(&str, &[&str], &[PathBuf])] = &[
        ("", &["/repo/pkg/sgconfig.yaml", "/repo/sgconfig.yml"], &[folder.join("sgconfig.yaml")]),
        (resolve, &["/repo/pkg/ccting.json"], &[folder.join("ccting.json")]),
        (resolve, &["/repo/ccting.json"], &[]),
        (resolve, &["/sgconfig.yaml", "/repo/pkg/ccting.json"], &[root.join("sgconfig.yaml"), folder.join("ccting.json")]),
        ("params = { resolve = 3 }", &["/repo/pkg/3"], &[]),
        (
            "",
            &["/sgconfig.yaml"],
            &[root.join("sgconfig.yaml")],
        ),
        (
            "",
            &["/repo/pkg/sgconfig.yml", "/repo/pkg/sgconfig.yaml", "/repo/sgconfig.yml"],
            &[folder.join("sgconfig.yml")],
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
            folder: &folder,
            top: &top,
            files: &[],
            fs: &present.iter().fold(FakeFiles::new(), |fs, path| fs.with_file(path, "")),
            env: &|_| None,
        };
        assert_eq!(ast_grep_reads(rule, &at), want, "{present:?}");
    }
}
