// codechi:test zut
use super::parse_rule_file_at::parse_rule_file_at;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn parse_rule_file_at_rows() {
    for (name, path, expected) in [
        ("nested", "/repo/sub/tao.toml", Some(("/repo/sub", vec!["nested-rule"]))),
        ("bare", "tao.toml", Some((".", vec!["bare-rule"]))),
        ("missing", "/repo/none.toml", None),
    ] {
        let files = FakeFiles::new()
            .with_file("/repo/sub/tao.toml", b"version = 1\n[[rule]]\nid = \"nested-rule\"\nengine = \"ruff\"\ncheck = \"F401\"\nfix = \"Remove import.\"\n")
            .with_file("tao.toml", b"version = 1\n[[rule]]\nid = \"bare-rule\"\nengine = \"ruff\"\ncheck = \"F401\"\nfix = \"Remove import.\"\n");
        let result = parse_rule_file_at(&files, Path::new(path));
        if let Some((folder, ids)) = expected {
            let file = result.unwrap_or_else(|problems| panic!("{name}: {problems:?}"));
            assert_eq!(file.folder, Path::new(folder), "{name}");
            assert_eq!(file.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ids, "{name}");
        } else {
            let problems = result.unwrap_err();
            assert_eq!(problems.len(), 1, "{name}");
            assert_eq!(problems[0].line, 0, "{name}");
            assert_eq!(problems[0].col, 0, "{name}");
            assert_eq!(problems[0].what, "cannot read /repo/none.toml: no such file or folder", "{name}");
            assert_eq!(problems[0].fix, "Pass the path of a readable tao.toml.", "{name}");
        }
    }
}
