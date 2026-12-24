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
        #[cfg(windows)]
        ("Windows local fallback", None, vec!["C:/local/sqlfluff/sqlfluff/setup.cfg"], vec!["C:/local/sqlfluff/sqlfluff/setup.cfg"]),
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
    for (label, config, files, want) in rows {
        let rule = Rule { config: config.map(String::from), ..Rule::new("r", Engine::Sqlfluff, "LT01") };
        let fs = files.into_iter().fold(FakeFiles::new(), |fs, path| fs.with_file(path, ""));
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
        let mut got = sqlfluff_reads(&rule, &at);
        got.sort();
        let mut want: Vec<PathBuf> = want.into_iter().map(PathBuf::from).collect();
        want.sort();
        assert_eq!(got, want, "{label}");
    }
}
