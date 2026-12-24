// codechi:test zut
use super::pylint_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{Engine, Rule};
use std::path::{Path, PathBuf};

const TOOL: &str = "[tool.pylint.main]\njobs = 1\n";

type Row<'a> = (&'a str, Option<&'a str>, Vec<(&'a str, &'a str)>, Vec<(&'a str, &'a str)>, Vec<&'a str>);

#[test]
fn pylint_reads_lists_the_configs_pylint_reads() {
    let home = vec![("HOME", "/h")];
    let folder = Path::new("/w/r/a");
    let rows: Vec<Row> = vec![
        ("plain rc before its TOML", None, home.clone(),
            vec![("pylintrc", ""), ("pylintrc.toml", TOOL)], vec!["pylintrc"]),
        ("plain rc TOML before dotted rc", None, home.clone(),
            vec![("pylintrc.toml", TOOL), (".pylintrc", "")], vec!["pylintrc.toml"]),
        ("dotted rc before its TOML", None, home.clone(),
            vec![(".pylintrc", ""), (".pylintrc.toml", TOOL)], vec![".pylintrc"]),
        ("dotted rc TOML before project", None, home.clone(),
            vec![(".pylintrc.toml", TOOL), ("pyproject.toml", TOOL)], vec![".pylintrc.toml"]),
        ("both rc TOMLs without pylint", None, home.clone(),
            vec![("pylintrc.toml", "[project]"), (".pylintrc.toml", "[project]"), ("pyproject.toml", TOOL)],
            vec!["pylintrc.toml", ".pylintrc.toml", "pyproject.toml"]),
        ("malformed top project", None, home.clone(),
            vec![("/w/r/pyproject.toml", "[tool.pylint"), ("/h/.pylintrc", "")], vec!["/w/r/pyproject.toml", "/h/.pylintrc"]),
        ("nearest project without pylint", None, home.clone(),
            vec![("pyproject.toml", "[project]"), ("/w/r/pyproject.toml", TOOL)], vec!["pyproject.toml"]),
        ("setup.cfg pylint.main before home", None, home.clone(),
            vec![("setup.cfg", "[pylint.main]\n"), ("/h/.pylintrc", "")], vec!["setup.cfg"]),
        ("home rc before system rc", None, home.clone(),
            vec![("/h/.pylintrc", ""), ("/etc/pylintrc", "")], vec!["/h/.pylintrc"]),
        ("trimmed pylint section", None, home.clone(),
            vec![("setup.cfg", "  [pylint] \t\n"), ("tox.ini", "[pylint.main]")], vec!["setup.cfg"]),
        ("parent rc TOML without pylint", None, home.clone(),
            vec![("__init__.py", ""), ("/w/r/pylintrc.toml", "[project]"), ("/w/r/pyproject.toml", TOOL)], vec!["/w/r/pylintrc.toml"]),
        ("home rc before config", None, home.clone(),
            vec![("/h/.pylintrc", ""), ("/h/.config/pylintrc", "")], vec!["/h/.pylintrc"]),
        ("unset home", None, vec![],
            vec![(".config/pylintrc", ""), ("~/.pylintrc", ""), ("/etc/pylintrc", "")], vec!["/etc/pylintrc"]),
        ("literal tilde home", None, vec![("HOME", "~")],
            vec![("~/.pylintrc", ""), ("~/.config/pylintrc", ""), ("/etc/pylintrc", "")], vec!["/etc/pylintrc"]),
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
    let mut failures = Vec::new();
    for (label, config, env, files, want) in rows {
        let rule = Rule { config: config.map(String::from), ..Rule::new("r", Engine::Pylint, "C0114") };
        let var = |name: &str| env.iter().find(|(key, _)| *key == name).map(|(_, value)| value.to_string());
        let at = ReadsAt {
            files: &[], folder, top: Path::new("/w/r"),
            fs: &files.into_iter().fold(FakeFiles::new(), |fs, (path, text)| fs.with_file(folder.join(path), text)),
            env: &var,
        };
        let got = pylint_reads(&rule, &at);
        let want: Vec<PathBuf> = want.into_iter().map(|path| folder.join(path)).collect();
        if got != want {
            failures.push(format!("{label}: got {got:?}, wanted {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
