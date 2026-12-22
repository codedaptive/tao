// codechi:test zut
use super::clippy_reads;
use crate::reads_at::ReadsAt;
use rules::{RelPath, RuleFile};
use std::path::{Path, PathBuf};

#[test]
fn clippy_reads_cases() {
    let rows: &[(&str, &str, &[&str], &[&str])] = &[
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
            files: &[RelPath::new("src/lib.rs")],
            read: &|path| present.iter().any(|p| path == Path::new(p)).then(|| {
                if path == Path::new("/repo/Cargo.toml") { "[workspace]".into() } else { String::new() }
            }),
            fs: &ports_fakes::FakeFiles::new(),
            env: &|key| match key {
                crate::HOME_VAR => Some("/home".into()),
                _ if key == variable => Some("/other".into()),
                _ => None,
            },
        };
        assert_eq!(clippy_reads(rule, &at), want.iter().map(PathBuf::from).collect::<Vec<_>>(), "{present:?}");
    }
}
