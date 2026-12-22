// codechi:test rit
use super::go_patterns;
use rules::RelPath;
use std::ffi::OsString;

#[test]
fn go_patterns_cases() {
    let folders = ["one", "one/deep", "docs"];
    let with_go = [".", "./one", "./one/...", "./one/deep", "./one/deep/...", "./two"];
    let rows: [(&str, &[&str], &[&str], &[&str]); 11] = [
        ("no paths", &[], &[], &with_go),
        ("a file: the package of its folder", &["one/main.go"], &["./one"], &with_go),
        ("a file at the top: the top package", &["top.go"], &["."], &with_go),
        ("a file in a folder below: that folder only", &["one/deep/deep.go"], &["./one/deep"], &with_go),
        ("a folder: everything under it", &["one"], &["./one/..."], &with_go),
        ("files of one package: it once, in order", &["two/main.go", "one/main.go", "two/other.go"], &["./two", "./one"], &with_go),
        ("a folder with no Go file is left out", &["docs", "one/main.go"], &["./one"], &with_go),
        ("a file whose folder holds no Go file", &["docs/README.md"], &[], &with_go),
        ("a README alone skips the top package", &["README.md"], &[], &with_go),
        ("main.go selects the top package alongside a README", &["README.md", "main.go"], &["."], &with_go),
        ("a non-Go file skips its Go package", &["docs/x.md"], &[], &["./docs"]),
    ];
    for (case, only, want, packages) in rows {
        let only: Vec<RelPath> = only.iter().map(|path| RelPath::new(path)).collect();
        let got = go_patterns(
            &only,
            |path| folders.contains(&path.as_str()),
            |pattern| packages.contains(&pattern),
        );
        let want: Vec<OsString> = want.iter().map(OsString::from).collect();
        assert_eq!(got, want, "{case}");
    }
}
