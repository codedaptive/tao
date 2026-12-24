// codechi:test zut
use super::clippy_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{RelPath, RuleFile};
use std::path::{Path, PathBuf};

#[test]
fn clippy_reads_cases() {
    let rows: &[(&str, &str, &[&str], &[&str])] = &[
        ("", "", &["/repo/pkg/z/Cargo.toml", "/repo/pkg/clippy.toml"], &[]),
        (
            "", "", &["/repo/pkg/Cargo.toml", "/repo/pkg/z/Cargo.toml", "/repo/pkg/a/Cargo.toml"],
            &["/repo/pkg/Cargo.toml", "/repo/pkg/a/Cargo.toml", "/repo/pkg/z/Cargo.toml"],
        ),
        (
            "", "", &["/repo/pkg/Cargo.toml", "/repo/Cargo.toml", "/repo/clippy.toml"],
            &["/repo/pkg/Cargo.toml", "/repo/Cargo.toml", "/repo/clippy.toml"],
        ),
        (
            "", "", &["/repo/pkg/Cargo.toml", "/repo/pkg/clippy.toml", "/repo/pkg/.clippy.toml"],
            &["/repo/pkg/Cargo.toml", "/repo/pkg/.clippy.toml"],
        ),
        (
            "", "CLIPPY_CONF_DIR", &["/repo/Cargo.toml", "/repo/clippy.toml", "/other/clippy.toml"],
            &["/repo/Cargo.toml", "/other/clippy.toml"],
        ),
        (
            "params = { max_nesting = 2 }", "", &["/repo/pkg/Cargo.toml", "/repo/pkg/clippy.toml"],
            &["/repo/pkg/Cargo.toml"],
        ),
    ];
    for &(extra, variable, present, want) in rows {
        let text = format!("version = 1\n[[rule]]\nid = \"a\"\nengine = \"clippy\"\ncheck = \"clippy::excessive_nesting\"\nfix = \"f\"\n{extra}");
        let rule = &RuleFile::parse(&text, Path::new(".")).unwrap().rules[0];
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files: &[
                RelPath::new("src/lib.rs"), RelPath::new("z/lib.rs"),
                RelPath::new("a/lib.rs"), RelPath::new("z/main.rs"),
            ],
            fs: &present.iter().fold(FakeFiles::new(), |fs, &path| {
                fs.with_file(path, if path == "/repo/Cargo.toml" { "[workspace]" } else { "" })
            }),
            env: &|key| match key {
                crate::HOME_VAR => Some("/home".into()),
                _ if key == variable => Some("/other".into()),
                _ => None,
            },
        };
        assert_eq!(clippy_reads(rule, &at), want.iter().map(PathBuf::from).collect::<Vec<_>>(), "{present:?}");
    }
}
