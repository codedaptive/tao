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
    let cases = rows.iter().map(|&(params, present, paths)| (params, present, FakeFiles::new(), Ok(paths.to_vec())));
    for (params, present, files, want) in cases.chain([(
        resolve, &["/repo/pkg/sgconfig.yml"][..], FakeFiles::new().with_file("/repo/pkg/ccting.json", b"\xff\xfe"),
        Err(if cfg!(windows) {
            "C:/repo/pkg/ccting.json: cctao cannot read it: not UTF-8 text; exceptions go in the rule file".into()
        } else {
            "/repo/pkg/ccting.json: cctao cannot read it: not UTF-8 text; exceptions go in the rule file".into()
        }),
    )]) {
        let text = "version = 1\n[[rule]]\nid = \"a\"\nengine = \"ast-grep\"\ncheck = \"rule.yml\"\nfix = \"f\"\n";
        let rule = &RuleFile::parse(&format!("{text}{params}"), Path::new(".")).unwrap().rules[0];
        let at = ReadsAt {
            folder: &folder,
            top: &top,
            files: &[],
            fs: &present.iter().fold(files, |fs, path| fs.with_file(path, "")),
            env: &|_| None,
        };
        let got = ast_grep_reads(rule, &at).map_err(|why| why.replace('\\', "/"));
        assert_eq!(got, want, "{params} {present:?}");
    }
}

#[test]
fn ast_grep_reads_resolve_nested_unreadable() {
    let text = "version = 1\n[[rule]]\nid = \"a\"\nengine = \"ast-grep\"\ncheck = \"rule.yml\"\nfix = \"f\"\nparams = { resolve = \"a/b/ccting.json\" }";
    let rule = &RuleFile::parse(text, Path::new(".")).unwrap().rules[0];
    let at = ReadsAt {
        folder: Path::new("/h/r/app"), top: Path::new("/h/r"), files: &[],
        fs: &FakeFiles::new().with_file("/h/r/app/a/b/ccting.json", b"\xff\xfe"), env: &|_| None,
    };
    let expected = if cfg!(windows) {
        r"/h/r/app\a\b\ccting.json: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/h/r/app/a/b/ccting.json: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(ast_grep_reads(rule, &at), Err(expected.into()));
}
