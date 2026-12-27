// codechi:test zut
use super::sqlfluff_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{Engine, Rule};
use std::path::{Path, PathBuf};

type Row<'a> = (&'a str, Option<&'a str>, Vec<&'a str>, Vec<&'a str>);

#[test]
fn sqlfluff_reads_lists_the_configs_sqlfluff_reads() {
    let rows: Vec<Row> = vec![
        ("no config anywhere", None, vec![], vec![]),
        (
            "each name at the top",
            None,
            vec!["/w/r/setup.cfg", "/w/r/tox.ini", "/w/r/pep8.ini", "/w/r/.sqlfluff", "/w/r/pyproject.toml"],
            vec!["/w/r/setup.cfg", "/w/r/tox.ini", "/w/r/pep8.ini", "/w/r/.sqlfluff", "/w/r/pyproject.toml"],
        ),
        ("the folder and the top", None, vec!["/w/r/a/.sqlfluff", "/w/r/.sqlfluff"], vec!["/w/r/a/.sqlfluff", "/w/r/.sqlfluff"]),
        (
            "the user config folders under the top",
            None,
            vec!["/w/r/.config/sqlfluff/.sqlfluff", "/w/r/Library/Application Support/sqlfluff/setup.cfg"],
            vec!["/w/r/.config/sqlfluff/.sqlfluff"],
        ),
        #[cfg(target_os = "macos")]
        ("mac fallback", None, vec!["/w/r/Library/Application Support/sqlfluff/setup.cfg"], vec!["/w/r/Library/Application Support/sqlfluff/setup.cfg"]),
        ("checked subfolder only", None, vec!["/w/r/a/sub/.sqlfluff", "/w/r/a/other/.sqlfluff"], vec!["/w/r/a/sub/.sqlfluff"]),
        ("nothing above the top", None, vec!["/w/.sqlfluff", "/setup.cfg"], vec![]),
        ("not the real HOME's user config", None, vec!["/h/.config/sqlfluff/.sqlfluff", "/h/.sqlfluff"], vec![]),
        ("no .sqlfluffignore", None, vec!["/w/r/a/.sqlfluffignore"], vec![]),
        (
            "the rule's config blocks nothing",
            Some("own.cfg"),
            vec!["/w/r/a/own.cfg", "/w/r/a/.sqlfluff"],
            vec!["/w/r/a/.sqlfluff"],
        ),
    ];
    let cases = rows.into_iter().map(|(label, config, files, paths)| {
        let fs = files.into_iter().fold(FakeFiles::new(), |fs, path| fs.with_file(path, ""));
        let mut want: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
        want.sort();
        (label, config, fs, Ok(want))
    });
    for (label, config, fs, want) in cases.chain([(
        "unreadable user config", None, FakeFiles::new().with_file("/w/r/.config/sqlfluff/.sqlfluff", b"\xff\xfe"),
        Err("/w/r/.config/sqlfluff/.sqlfluff: cctao cannot read it: not UTF-8 text; exceptions go in the rule file".into()),
    )]) {
        let rule = Rule { config: config.map(String::from), ..Rule::new("r", Engine::Sqlfluff, "LT01") };
        let var = |name: &str| match name {
            "HOME" => Some("/h".into()),
            #[cfg(windows)]
            "LOCALAPPDATA" => Some("C:/local".into()),
            _ => None,
        };
        let at = ReadsAt {
            files: &[rules::RelPath::new("sub/a.sql")], folder: Path::new("/w/r/a"), top: Path::new("/w/r"),
            fs: &fs, env: &var,
        };
        let mut got = sqlfluff_reads(&rule, &at).map_err(|why| why.replace('\\', "/"));
        if let Ok(paths) = &mut got { paths.sort(); }
        assert_eq!(got, want, "{label}");
    }
    let text = |paths: &[PathBuf]| paths.iter().map(|path| path.to_string_lossy().into_owned()).collect::<Vec<_>>();
    let check_text = |label: &str, local: Option<&str>, present: &str, expected: PathBuf| {
        let at = ReadsAt {
            files: &[rules::RelPath::new("sub/a.sql")], folder: Path::new("/w/r/a"), top: Path::new("/w/r"),
            fs: &FakeFiles::new().with_file(present, ""),
            env: &|key| match key {
                "HOME" => Some("/h".into()),
                "LOCALAPPDATA" => local.map(String::from),
                _ => None,
            },
        };
        let got = sqlfluff_reads(&Rule::new("r", Engine::Sqlfluff, "LT01"), &at);
        assert_eq!(got.map(|paths| text(&paths)), Ok(text(&[expected])), "{label}");
    };
    if cfg!(windows) {
        check_text(
            "Windows separators: local fallback, sqlfluff_reads.rs:20",
            Some("C:/local"),
            "C:/local/sqlfluff/sqlfluff/setup.cfg",
            Path::new("C:/local").join("sqlfluff").join("sqlfluff").join("setup.cfg"),
        );
        check_text(
            "Windows separators: top .config/sqlfluff, sqlfluff_reads.rs:12",
            None,
            "/w/r/.config/sqlfluff/.sqlfluff",
            Path::new("/w/r").join(".config").join("sqlfluff").join(".sqlfluff"),
        );
    }
}

#[test]
fn sqlfluff_reads_nested_unreadable_two_deep() {
    let rule = Rule::new("r", Engine::Sqlfluff, "LT01");
    let at = ReadsAt {
        folder: Path::new("/w/r/a"), top: Path::new("/w/r"), files: &[rules::RelPath::new("sub/deep/a.sql")],
        fs: &FakeFiles::new().with_file("/w/r/a/sub/deep/.sqlfluff", b"\xff\xfe"),
        env: &|key| match key {
            "HOME" => Some("/h".into()),
            #[cfg(windows)]
            "LOCALAPPDATA" => Some("C:/local".into()),
            _ => None,
        },
    };
    let expected = if cfg!(windows) {
        "/w/r/a\\sub\\deep\\.sqlfluff: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/w/r/a/sub/deep/.sqlfluff: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(sqlfluff_reads(&rule, &at), Err(expected.to_string()));
}

#[test]
fn sqlfluff_reads_localappdata_nested_unreadable() {
    let rule = Rule::new("r", Engine::Sqlfluff, "LT01");
    let at = ReadsAt {
        folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[],
        fs: &FakeFiles::new().with_file("/repo/pkg/u/h/sqlfluff/sqlfluff/.sqlfluff", b"\xff\xfe")
            .with_file("/repo/pkg/.sqlfluff", b"\xff\xfe"),
        env: &|key| (key == "LOCALAPPDATA").then(|| "u/h".into()),
    };
    let expected = if cfg!(windows) {
        r"/repo/pkg\u\h\sqlfluff\sqlfluff\.sqlfluff: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/repo/pkg/.sqlfluff: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(sqlfluff_reads(&rule, &at), Err(expected.into()));
}
