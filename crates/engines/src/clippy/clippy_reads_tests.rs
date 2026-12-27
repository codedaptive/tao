// codechi:test zut
use super::clippy_reads;
use crate::reads_at::ReadsAt;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use rules::{RelPath, RuleFile};
use std::path::{Path, PathBuf};

const NOT_TEXT: &str = "not text";

type Row<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)], Option<u64>, Result<&'a [&'a str], &'a str>);

#[test]
fn clippy_reads_nested_unreadable_cargo_two_deep() {
    let text = "version = 1\n[[rule]]\nid = \"a\"\nengine = \"clippy\"\ncheck = \"clippy::excessive_nesting\"\nfix = \"f\"\n";
    let rule = &RuleFile::parse(text, Path::new(".")).unwrap().rules[0];
    let at = ReadsAt {
        folder: Path::new("/repo/pkg"),
        top: Path::new("/repo"),
        files: &[RelPath::new("a/b/lib.rs")],
        fs: &FakeFiles::new().with_file("/repo/pkg/Cargo.toml", "")
            .with_file("/repo/pkg/a/b/Cargo.toml", b"\xff\xfe"),
        env: &|key| (key == crate::HOME_VAR).then(|| "/home".into()),
    };
    let expected = if cfg!(windows) {
        "/repo/pkg\\a\\b\\Cargo.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/repo/pkg/a/b/Cargo.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(clippy_reads(rule, &at), Err(expected.to_string()));
}

#[test]
fn clippy_reads_cases() {
    let rows: &[Row] = &[
        ("", "", &[("/repo/pkg/z/Cargo.toml", ""), ("/repo/pkg/clippy.toml", "")], None, Ok(&[])),
        (
            "", "", &[("/repo/pkg/Cargo.toml", ""), ("/repo/pkg/z/Cargo.toml", ""), ("/repo/pkg/a/Cargo.toml", "")], None,
            Ok(&["/repo/pkg/Cargo.toml", "/repo/pkg/a/Cargo.toml", "/repo/pkg/z/Cargo.toml"]),
        ),
        (
            "", "", &[("/repo/pkg/Cargo.toml", ""), ("/repo/Cargo.toml", "[workspace]"), ("/repo/clippy.toml", "")], None,
            Ok(&["/repo/pkg/Cargo.toml", "/repo/Cargo.toml", "/repo/clippy.toml"]),
        ),
        (
            "", "", &[("/repo/Cargo.toml", "[workspace]"), ("/repo/clippy.toml", "")], None,
            Ok(&["/repo/Cargo.toml", "/repo/clippy.toml"]),
        ),
        (
            "", "", &[("/repo/pkg/Cargo.toml", ""), ("/repo/pkg/clippy.toml", ""), ("/repo/pkg/.clippy.toml", "")], None,
            Ok(&["/repo/pkg/Cargo.toml", "/repo/pkg/.clippy.toml"]),
        ),
        (
            "", "CLIPPY_CONF_DIR",
            &[("/repo/Cargo.toml", "[workspace]"), ("/repo/clippy.toml", ""), ("/other/clippy.toml", "")], None,
            Ok(&["/repo/Cargo.toml", "/other/clippy.toml"]),
        ),
        (
            "params = { max_nesting = 2 }", "", &[("/repo/pkg/Cargo.toml", ""), ("/repo/pkg/clippy.toml", "")], None,
            Ok(&["/repo/pkg/Cargo.toml"]),
        ),
        (
            "", "", &[("/repo/pkg/Cargo.toml", ""), ("/repo/Cargo.toml", "[workspace]")], Some(1),
            Err("/repo/pkg/Cargo.toml: cctao cannot read it: permission denied; exceptions go in the rule file"),
        ),
        (
            "", "", &[("/repo/pkg/Cargo.toml", "")], Some(2),
            Err("/repo/pkg/src/Cargo.toml: cctao cannot read it: permission denied; exceptions go in the rule file"),
        ),
        (
            "", "", &[("/repo/pkg/Cargo.toml", NOT_TEXT)], None,
            Err("/repo/pkg/Cargo.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
        ),
        (
            "", "", &[("/repo/pkg/Cargo.toml", ""), ("/repo/pkg/.clippy.toml", NOT_TEXT), ("/repo/pkg/clippy.toml", "")], None,
            Err("/repo/pkg/.clippy.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
        ),
    ];
    for &(extra, variable, present, failing_look, want) in rows {
        let text = format!("version = 1\n[[rule]]\nid = \"a\"\nengine = \"clippy\"\ncheck = \"clippy::excessive_nesting\"\nfix = \"f\"\n{extra}");
        let rule = &RuleFile::parse(&text, Path::new(".")).unwrap().rules[0];
        let mut fs = present.iter().fold(FakeFiles::new(), |fs, &(path, text)| {
            fs.with_file(path, if text == NOT_TEXT { b"\xff\xfe".as_slice() } else { text.as_bytes() })
        });
        if let Some(call) = failing_look {
            fs = fs.with_failing_call(FilesOp::ReadInfo, call, FileError::Other("permission denied".into()));
        }
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files: &[
                RelPath::new("src/lib.rs"), RelPath::new("z/lib.rs"),
                RelPath::new("a/lib.rs"), RelPath::new("z/main.rs"),
            ],
            fs: &fs,
            env: &|key| match key {
                crate::HOME_VAR => Some("/home".into()),
                _ if key == variable => Some("/other".into()),
                _ => None,
            },
        };
        let want = want.map(|paths| paths.iter().map(PathBuf::from).collect::<Vec<_>>()).map_err(String::from);
        let got = clippy_reads(rule, &at).map_err(|why| why.replace('\\', "/"));
        assert_eq!(got, want, "{present:?} {failing_look:?}");
    }
}

#[test]
fn clippy_reads_conf_dir_nested_unreadable() {
    let rule = rules::Rule::new("r", rules::Engine::Clippy, "clippy::excessive_nesting");
    let at = ReadsAt {
        folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[],
        fs: &FakeFiles::new().with_file("/repo/pkg/Cargo.toml", "")
            .with_file("/repo/pkg/cfg/clippy/.clippy.toml", b"\xff\xfe"),
        env: &|key| (key == "CLIPPY_CONF_DIR").then(|| "cfg/clippy".into()),
    };
    let expected = if cfg!(windows) {
        r"/repo/pkg\cfg\clippy\.clippy.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/repo/pkg/cfg/clippy/.clippy.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(clippy_reads(&rule, &at), Err(expected.into()));
}
