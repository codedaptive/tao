// codechi:test zut
use super::parse_rule_file_at::parse_rule_file_at;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn parse_rule_file_at_rows() {
    for (name, path, expected) in [
        ("nested", "/repo/sub/tao.toml", Ok(("/repo/sub", vec!["nested-rule"]))),
        ("bare", "tao.toml", Ok((".", vec!["bare-rule"]))),
        ("missing", "/repo/none.toml", Err((0, 0, "cannot read /repo/none.toml: no such file or folder"))),
        ("not utf8", "/repo/bad.toml", Err((0, 0, "cannot read /repo/bad.toml: not UTF-8 text"))),
        ("unknown key", "/repo/invalid.toml", Err((2, 1, "unknown key `bogus` in the top level"))),
    ] {
        let files = FakeFiles::new()
            .with_file("/repo/invalid.toml", b"version = 1\nbogus = 3\n")
            .with_file("/repo/sub/tao.toml", b"version = 1\n[[rule]]\nid = \"nested-rule\"\nengine = \"ruff\"\ncheck = \"F401\"\nfix = \"Remove import.\"\n")
            .with_file("tao.toml", b"version = 1\n[[rule]]\nid = \"bare-rule\"\nengine = \"ruff\"\ncheck = \"F401\"\nfix = \"Remove import.\"\n")
            .with_file("/repo/bad.toml", &[0xff, 0xfe]);
        let result = parse_rule_file_at(&files, Path::new(path));
        if let Ok((folder, ids)) = expected {
            let file = result.unwrap_or_else(|problems| panic!("{name}: {problems:?}"));
            assert_eq!(file.folder, Path::new(folder), "{name}");
            assert_eq!(file.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ids, "{name}");
        } else {
            let problems = result.unwrap_err();
            assert_eq!(problems.len(), 1, "{name}");
            let problem = &problems[0];
            let (line, col, what) = expected.unwrap_err();
            assert_eq!((problem.line, problem.col, problem.what.as_str()), (line, col, what), "{name}");
            if line == 0 {
                assert_eq!(problem.fix, "Pass the path of a readable tao.toml.", "{name}");
            }
        }
    }
}
