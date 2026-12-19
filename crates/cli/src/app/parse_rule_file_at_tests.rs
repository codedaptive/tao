// codechi:test zut
use super::parse_rule_file_at::parse_rule_file_at;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn parse_rule_file_at_rows() {
    for (name, path, folder) in [
        ("nested", "/repo/sub/tao.toml", Some("/repo/sub")),
        ("bare", "tao.toml", Some(".")),
        ("missing", "/repo/none.toml", None),
    ] {
        let files = FakeFiles::new()
            .with_file("/repo/sub/tao.toml", b"version = 1\n")
            .with_file("tao.toml", b"version = 1\n");
        let result = parse_rule_file_at(&files, Path::new(path));
        if let Some(folder) = folder {
            assert_eq!(result.unwrap_or_else(|problems| panic!("{name}: {problems:?}")).folder, Path::new(folder), "{name}");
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
