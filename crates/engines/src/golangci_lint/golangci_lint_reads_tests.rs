// codechi:test zut
use super::golangci_lint_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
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
        (
            "", &[],
            &[],
        ),
        (
            "", &["/repo/pkg/src/.golangci.json"],
            &[],
        ),
    ];
    let check = |extra: &str, present: &[&str], files: FakeFiles, want: Result<&[&str], &str>| {
        let text = format!("version = 1\n[[rule]]\nid = \"a\"\nengine = \"golangci-lint\"\ncheck = \"govet\"\nfix = \"f\"\n{extra}");
        let rule = &RuleFile::parse(&text, Path::new(".")).unwrap().rules[0];
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files: &[RelPath::new("src/a.go")],
            fs: &present.iter().fold(files, |fs, path| fs.with_file(path, "")),
            env: &|key| (key == crate::HOME_VAR && present.contains(&"/home/.golangci.json")).then(|| "/home".into()),
        };
        let want = want.map(|paths| paths.iter().map(PathBuf::from).collect::<Vec<_>>()).map_err(String::from);
        let got = golangci_lint_reads(rule, &at).map_err(|why| why.replace('\\', "/"));
        assert_eq!(got, want, "{present:?}");
    };
    for &(extra, present, want) in rows {
        check(extra, present, FakeFiles::new(), Ok(want));
    }
    check("", &["/repo/.golangci.yml"], FakeFiles::new().with_file("/repo/pkg/.golangci.toml", b"\xff\xfe"),
        Err("/repo/pkg/.golangci.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"));
    for row in include_str!("fixtures/config_order.txt").lines() {
        let (extensions, picked) = row.strip_prefix("present: ").unwrap().split_once(" -> ").unwrap();
        let paths: Vec<_> = extensions.split_whitespace().map(|ext| format!("/repo/pkg/.golangci.{ext}")).collect();
        check("", &paths.iter().map(String::as_str).collect::<Vec<_>>(), FakeFiles::new(), Ok(&[&format!("/repo/pkg/{picked}")]));
    }
}

#[test]
fn golangci_lint_reads_home_nested_unreadable() {
    let rule = rules::Rule::new("r", rules::Engine::GolangciLint, "govet");
    let at = ReadsAt {
        folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[],
        fs: &FakeFiles::new().with_file("/repo/pkg/u/h/.golangci.yml", b"\xff\xfe"),
        env: &|key| (key == crate::HOME_VAR).then(|| "u/h".into()),
    };
    let expected = if cfg!(windows) {
        r"/repo/pkg\u\h\.golangci.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/repo/pkg/u/h/.golangci.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(golangci_lint_reads(&rule, &at), Err(expected.into()));
}
