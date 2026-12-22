// codechi:test zut
use super::pylint_reads;
use crate::reads_at::ReadsAt;
use rules::{Engine, Rule};
use std::path::{Path, PathBuf};

const TOOL: &str = "[tool.pylint.main]\njobs = 1\n";

type Row<'a> = (&'a str, Option<&'a str>, Vec<(&'a str, &'a str)>, Vec<(&'a str, &'a str)>, Vec<&'a str>);

#[test]
fn pylint_reads_lists_the_configs_pylint_reads() {
    let home = vec![("HOME", "/h")];
    let rows: Vec<Row> = vec![
        ("no config anywhere", None, home.clone(), vec![], vec![]),
        (".pylintrc in the folder", None, home.clone(), vec![("/w/r/a/.pylintrc", "")], vec!["/w/r/a/.pylintrc"]),
        (
            "pylintrc before .pylintrc",
            None,
            home.clone(),
            vec![("/w/r/a/.pylintrc", ""), ("/w/r/a/pylintrc", "")],
            vec!["/w/r/a/pylintrc"],
        ),
        (
            "pyproject.toml without tool.pylint is read, tox.ini with [pylint.main] is used",
            None,
            home.clone(),
            vec![("/w/r/a/pyproject.toml", "[project]\n"), ("/w/r/a/tox.ini", "[pylint.main]\njobs=1\n")],
            vec!["/w/r/a/pyproject.toml", "/w/r/a/tox.ini"],
        ),
        (
            "setup.cfg without a pylint section, then the home .pylintrc",
            None,
            home.clone(),
            vec![("/w/r/a/setup.cfg", "[flake8]\n"), ("/h/.pylintrc", "")],
            vec!["/w/r/a/setup.cfg", "/h/.pylintrc"],
        ),
        (
            "a package's parent rc",
            None,
            home.clone(),
            vec![("/w/r/a/__init__.py", ""), ("/w/r/.pylintrc", ""), ("/w/r/pyproject.toml", TOOL)],
            vec!["/w/r/.pylintrc"],
        ),
        ("no package: the parent rc is not read", None, home.clone(), vec![("/w/r/.pylintrc", "")], vec![]),
        ("the top's pyproject.toml with tool.pylint", None, home.clone(), vec![("/w/r/pyproject.toml", TOOL)], vec!["/w/r/pyproject.toml"]),
        ("no pyproject.toml above the top", None, home.clone(), vec![("/w/pyproject.toml", TOOL)], vec![]),
        (
            "PYLINTRC naming a file",
            None,
            vec![("HOME", "/h"), ("PYLINTRC", "/p/rc")],
            vec![("/p/rc", ""), ("/h/.pylintrc", "")],
            vec!["/p/rc"],
        ),
        (
            "PYLINTRC naming no file: the home config",
            None,
            vec![("HOME", "/h"), ("PYLINTRC", "/p/rc")],
            vec![("/h/.config/pylintrc", "")],
            vec!["/h/.config/pylintrc"],
        ),
        ("/etc/pylintrc last", None, home.clone(), vec![("/etc/pylintrc", "")], vec!["/etc/pylintrc"]),
        (
            "HOME /root is skipped",
            None,
            vec![("HOME", "/root")],
            vec![("/root/.pylintrc", ""), ("/etc/pylintrc", "")],
            vec!["/etc/pylintrc"],
        ),
        (
            "the rule's config blocks discovery",
            Some("own.rc"),
            home.clone(),
            vec![("/w/r/a/own.rc", ""), ("/w/r/a/.pylintrc", ""), ("/h/.pylintrc", "")],
            vec![],
        ),
    ];
    for (label, config, env, files, want) in rows {
        let rule = Rule { config: config.map(String::from), ..Rule::new("r", Engine::Pylint, "C0114") };
        let read = |path: &Path| files.iter().find(|(at, _)| Path::new(at) == path).map(|(_, text)| text.to_string());
        let var = |name: &str| env.iter().find(|(key, _)| *key == name).map(|(_, value)| value.to_string());
        let at = ReadsAt {
            files: &[], folder: Path::new("/w/r/a"), top: Path::new("/w/r"), read: &read,
            fs: &ports_fakes::FakeFiles::new(), env: &var,
        };
        let mut got = pylint_reads(&rule, &at);
        got.sort();
        let mut want: Vec<PathBuf> = want.into_iter().map(PathBuf::from).collect();
        want.sort();
        assert_eq!(got, want, "{label}");
    }
}
