// codechi:test zut
use super::mypy_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{Engine, Rule};
use std::path::{Path, PathBuf};

const NOT_TEXT: &str = "not text";

type Row<'a> = (&'a str, Option<&'a str>, Vec<(&'a str, &'a str)>, Result<Vec<&'a str>, &'a str>);

#[test]
fn mypy_reads_lists_the_pinned_config() {
    let rows: Vec<Row> = vec![
        ("no config anywhere", None, vec![], Ok(vec![])),
        ("mypy.ini in the folder", None, vec![("/w/r/a/mypy.ini", "")], Ok(vec!["/w/r/a/mypy.ini"])),
        ("setup.cfg with [mypy] at the top", None, vec![("/w/r/setup.cfg", "[mypy]\n")], Ok(vec!["/w/r/setup.cfg"])),
        ("the user config is never read", None, vec![("/h/.config/mypy/config", "[mypy]\n"), ("/h/.mypy.ini", "")], Ok(vec![])),
        (
            "the rule's config blocks discovery",
            Some("own.ini"),
            vec![("/w/r/a/own.ini", "[mypy]\n"), ("/w/r/a/mypy.ini", "")],
            Ok(vec!["/w/r/a/own.ini"]),
        ),
        ("the rule's config that does not exist", Some("own.ini"), vec![("/w/r/a/mypy.ini", "")], Ok(vec![])),
        (
            "an unreadable candidate before the one that counts",
            None,
            vec![("/w/r/a/pyproject.toml", NOT_TEXT), ("/w/r/mypy.ini", "")],
            Err("/w/r/a/pyproject.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
        ),
        (
            "the rule's config unreadable",
            Some("own.ini"),
            vec![("/w/r/a/own.ini", NOT_TEXT), ("/w/r/a/mypy.ini", "")],
            Err("/w/r/a/own.ini: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
        ),
    ];
    for (label, config, files, want) in rows {
        let rule = Rule { config: config.map(String::from), ..Rule::new("r", Engine::Mypy, "attr-defined") };
        let var = |name: &str| (name == "HOME").then(|| "/h".to_string());
        let at = ReadsAt {
            files: &[], folder: Path::new("/w/r/a"), top: Path::new("/w/r"),
            fs: &files.into_iter().fold(FakeFiles::new(), |fs, (path, text)| {
                fs.with_file(path, if text == NOT_TEXT { b"\xff\xfe".as_slice() } else { text.as_bytes() })
            }),
            env: &var,
        };
        let want = want.map(|paths| paths.into_iter().map(PathBuf::from).collect::<Vec<_>>()).map_err(String::from);
        assert_eq!(mypy_reads(&rule, &at).map_err(|why| why.replace('\\', "/")), want, "{label}");
    }
}

#[test]
fn mypy_reads_explicit_config_nested_unreadable() {
    let mut rule = Rule::new("r", Engine::Mypy, "attr-defined");
    rule.config = Some("a/b/own.ini".into());
    let at = ReadsAt {
        folder: Path::new("/h/r/app"), top: Path::new("/h/r"), files: &[],
        fs: &FakeFiles::new().with_file("/h/r/app/a/b/own.ini", b"\xff\xfe"), env: &|_| None,
    };
    let expected = if cfg!(windows) {
        r"/h/r/app\a\b\own.ini: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/h/r/app/a/b/own.ini: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(mypy_reads(&rule, &at), Err(expected.into()));
}
