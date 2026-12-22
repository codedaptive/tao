// codechi:test zut
use super::mypy_reads;
use crate::reads_at::ReadsAt;
use rules::{Engine, Rule};
use std::path::{Path, PathBuf};

type Row<'a> = (&'a str, Option<&'a str>, Vec<(&'a str, &'a str)>, Vec<&'a str>);

#[test]
fn mypy_reads_lists_the_pinned_config() {
    let rows: Vec<Row> = vec![
        ("no config anywhere", None, vec![], vec![]),
        ("mypy.ini in the folder", None, vec![("/w/r/a/mypy.ini", "")], vec!["/w/r/a/mypy.ini"]),
        ("setup.cfg with [mypy] at the top", None, vec![("/w/r/setup.cfg", "[mypy]\n")], vec!["/w/r/setup.cfg"]),
        ("the user config is never read", None, vec![("/h/.config/mypy/config", "[mypy]\n"), ("/h/.mypy.ini", "")], vec![]),
        (
            "the rule's config blocks discovery",
            Some("own.ini"),
            vec![("/w/r/a/own.ini", "[mypy]\n"), ("/w/r/a/mypy.ini", "")],
            vec!["/w/r/a/own.ini"],
        ),
        ("the rule's config that does not exist", Some("own.ini"), vec![("/w/r/a/mypy.ini", "")], vec![]),
    ];
    for (label, config, files, want) in rows {
        let rule = Rule { config: config.map(String::from), ..Rule::new("r", Engine::Mypy, "attr-defined") };
        let read = |path: &Path| files.iter().find(|(at, _)| Path::new(at) == path).map(|(_, text)| text.to_string());
        let var = |name: &str| (name == "HOME").then(|| "/h".to_string());
        let at = ReadsAt {
            files: &[], folder: Path::new("/w/r/a"), top: Path::new("/w/r"), read: &read,
            fs: &ports_fakes::FakeFiles::new(), env: &var,
        };
        let want: Vec<PathBuf> = want.into_iter().map(PathBuf::from).collect();
        assert_eq!(mypy_reads(&rule, &at), want, "{label}");
    }
}
