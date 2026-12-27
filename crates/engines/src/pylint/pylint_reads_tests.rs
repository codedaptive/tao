// codechi:test zut
use super::pylint_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{Engine, Rule};
use std::path::{Path, PathBuf};

const TOOL: &str = "[tool.pylint.main]\njobs = 1\n";
const NOT_TEXT: &str = "not text";

type Row<'a> =
    (&'a str, Option<&'a str>, Vec<(&'a str, &'a str)>, Vec<(&'a str, &'a str)>, Result<Vec<&'a str>, &'a str>);

#[test]
fn pylint_reads_lists_the_configs_pylint_reads() {
    let home = vec![("HOME", "/h")];
    let folder = Path::new("/w/r/a");
    let rows: Vec<Row> = vec![
        ("plain rc before its TOML", None, home.clone(),
            vec![("pylintrc", ""), ("pylintrc.toml", TOOL)], Ok(vec!["pylintrc"])),
        ("plain rc TOML before dotted rc", None, home.clone(),
            vec![("pylintrc.toml", TOOL), (".pylintrc", "")], Ok(vec!["pylintrc.toml"])),
        ("dotted rc before its TOML", None, home.clone(),
            vec![(".pylintrc", ""), (".pylintrc.toml", TOOL)], Ok(vec![".pylintrc"])),
        ("dotted rc TOML before project", None, home.clone(),
            vec![(".pylintrc.toml", TOOL), ("pyproject.toml", TOOL)], Ok(vec![".pylintrc.toml"])),
        ("both rc TOMLs without pylint", None, home.clone(),
            vec![("pylintrc.toml", "[project]"), (".pylintrc.toml", "[project]"), ("pyproject.toml", TOOL)],
            Ok(vec!["pylintrc.toml", ".pylintrc.toml", "pyproject.toml"])),
        ("malformed top project", None, home.clone(),
            vec![("/w/r/pyproject.toml", "[tool.pylint"), ("/h/.pylintrc", "")], Ok(vec!["/w/r/pyproject.toml", "/h/.pylintrc"])),
        ("nearest project without pylint", None, home.clone(),
            vec![("pyproject.toml", "[project]"), ("/w/r/pyproject.toml", TOOL)], Ok(vec!["pyproject.toml"])),
        ("setup.cfg pylint.main before home", None, home.clone(),
            vec![("setup.cfg", "[pylint.main]\n"), ("/h/.pylintrc", "")], Ok(vec!["setup.cfg"])),
        ("home rc before system rc", None, home.clone(),
            vec![("/h/.pylintrc", ""), ("/etc/pylintrc", "")], Ok(vec!["/h/.pylintrc"])),
        ("trimmed pylint section", None, home.clone(),
            vec![("setup.cfg", "  [pylint] \t\n"), ("tox.ini", "[pylint.main]")], Ok(vec!["setup.cfg"])),
        ("parent rc TOML without pylint", None, home.clone(),
            vec![("__init__.py", ""), ("/w/r/pylintrc.toml", "[project]"), ("/w/r/pyproject.toml", TOOL)], Ok(vec!["/w/r/pylintrc.toml"])),
        ("home rc before config", None, home.clone(),
            vec![("/h/.pylintrc", ""), ("/h/.config/pylintrc", "")], Ok(vec!["/h/.pylintrc"])),
        ("unset home", None, vec![],
            vec![(".config/pylintrc", ""), ("~/.pylintrc", ""), ("/etc/pylintrc", "")], Ok(vec!["/etc/pylintrc"])),
        ("literal tilde home", None, vec![("HOME", "~")],
            vec![("~/.pylintrc", ""), ("~/.config/pylintrc", ""), ("/etc/pylintrc", "")], Ok(vec!["/etc/pylintrc"])),
        ("no config anywhere", None, home.clone(), vec![], Ok(vec![])),
        (".pylintrc in the folder", None, home.clone(), vec![("/w/r/a/.pylintrc", "")], Ok(vec!["/w/r/a/.pylintrc"])),
        (
            "pylintrc before .pylintrc",
            None,
            home.clone(),
            vec![("/w/r/a/.pylintrc", ""), ("/w/r/a/pylintrc", "")],
            Ok(vec!["/w/r/a/pylintrc"]),
        ),
        (
            "pyproject.toml without tool.pylint is read, tox.ini with [pylint.main] is used",
            None,
            home.clone(),
            vec![("/w/r/a/pyproject.toml", "[project]\n"), ("/w/r/a/tox.ini", "[pylint.main]\njobs=1\n")],
            Ok(vec!["/w/r/a/pyproject.toml", "/w/r/a/tox.ini"]),
        ),
        (
            "setup.cfg without a pylint section, then the home .pylintrc",
            None,
            home.clone(),
            vec![("/w/r/a/setup.cfg", "[flake8]\n"), ("/h/.pylintrc", "")],
            Ok(vec!["/w/r/a/setup.cfg", "/h/.pylintrc"]),
        ),
        (
            "a package's parent rc",
            None,
            home.clone(),
            vec![("/w/r/a/__init__.py", ""), ("/w/r/.pylintrc", ""), ("/w/r/pyproject.toml", TOOL)],
            Ok(vec!["/w/r/.pylintrc"]),
        ),
        ("no package: the parent rc is not read", None, home.clone(), vec![("/w/r/.pylintrc", "")], Ok(vec![])),
        ("the top's pyproject.toml with tool.pylint", None, home.clone(), vec![("/w/r/pyproject.toml", TOOL)], Ok(vec!["/w/r/pyproject.toml"])),
        ("no pyproject.toml above the top", None, home.clone(), vec![("/w/pyproject.toml", TOOL)], Ok(vec![])),
        (
            "PYLINTRC naming a file",
            None,
            vec![("HOME", "/h"), ("PYLINTRC", "/p/rc")],
            vec![("/p/rc", ""), ("/h/.pylintrc", "")],
            Ok(vec!["/p/rc"]),
        ),
        (
            "PYLINTRC naming no file: the home config",
            None,
            vec![("HOME", "/h"), ("PYLINTRC", "/p/rc")],
            vec![("/h/.config/pylintrc", "")],
            Ok(vec!["/h/.config/pylintrc"]),
        ),
        ("/etc/pylintrc last", None, home.clone(), vec![("/etc/pylintrc", "")], Ok(vec!["/etc/pylintrc"])),
        (
            "HOME /root is skipped",
            None,
            vec![("HOME", "/root")],
            vec![("/root/.pylintrc", ""), ("/etc/pylintrc", "")],
            Ok(vec!["/etc/pylintrc"]),
        ),
        (
            "the rule's config blocks discovery",
            Some("own.rc"),
            home.clone(),
            vec![("/w/r/a/own.rc", ""), ("/w/r/a/.pylintrc", ""), ("/h/.pylintrc", "")],
            Ok(vec![]),
        ),
        (
            "unreadable setup.cfg before the home rc",
            None,
            home.clone(),
            vec![("setup.cfg", NOT_TEXT), ("/h/.pylintrc", "")],
            Err("/w/r/a/setup.cfg: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
        ),
        (
            "unreadable pyproject.toml at the top",
            None,
            home.clone(),
            vec![("/w/r/pyproject.toml", NOT_TEXT), ("/h/.pylintrc", "")],
            Err("/w/r/pyproject.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
        ),
        (
            "unreadable PYLINTRC file",
            None,
            vec![("HOME", "/h"), ("PYLINTRC", "/p/rc")],
            vec![("/p/rc", NOT_TEXT), ("/h/.pylintrc", "")],
            Err("/p/rc: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
        ),
        (
            "unreadable home rc after the rc that counts",
            None,
            home.clone(),
            vec![("pylintrc", ""), ("/h/.pylintrc", NOT_TEXT)],
            Ok(vec!["pylintrc"]),
        ),
    ];
    let mut failures = Vec::new();
    for (label, config, env, files, want) in rows {
        let rule = Rule { config: config.map(String::from), ..Rule::new("r", Engine::Pylint, "C0114") };
        let var = |name: &str| env.iter().find(|(key, _)| *key == name).map(|(_, value)| value.to_string());
        let at = ReadsAt {
            files: &[], folder, top: Path::new("/w/r"),
            fs: &files.into_iter().fold(FakeFiles::new(), |fs, (path, text)| {
                let bytes = if text == NOT_TEXT { b"\xff\xfe".as_slice() } else { text.as_bytes() };
                fs.with_file(folder.join(path), bytes)
            }),
            env: &var,
        };
        let got = pylint_reads(&rule, &at).map_err(|why| why.replace('\\', "/"));
        let want = want
            .map(|paths| paths.into_iter().map(|path| folder.join(path)).collect::<Vec<_>>())
            .map_err(String::from);
        if got != want {
            failures.push(format!("{label}: got {got:?}, wanted {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    if cfg!(windows) {
        let text = |paths: &[PathBuf]| paths.iter().map(|path| path.to_string_lossy().into_owned()).collect::<Vec<_>>();
        let at = ReadsAt {
            files: &[], folder, top: Path::new("/w/r"),
            fs: &FakeFiles::new().with_file("/h/.config/pylintrc", ""),
            env: &|key| (key == "HOME").then(|| "/h".into()),
        };
        assert_eq!(
            pylint_reads(&Rule::new("r", Engine::Pylint, "C0114"), &at).map(|paths| text(&paths)),
            Ok(text(&[Path::new("/h").join(".config").join("pylintrc")])),
            "Windows separators: home .config/pylintrc, pylint_reads.rs:61"
        );
    }
}

#[test]
fn pylint_reads_pylintrc_nested_unreadable() {
    let rule = rules::Rule::new("r", rules::Engine::Pylint, "C0114");
    let at = ReadsAt {
        folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[],
        fs: &FakeFiles::new().with_file("/repo/pkg/cfg/py/own", b"\xff\xfe"),
        env: &|key| (key == "PYLINTRC").then(|| "cfg/py/own".into()),
    };
    let expected = if cfg!(windows) {
        r"/repo/pkg\cfg\py\own: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/repo/pkg/cfg/py/own: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(pylint_reads(&rule, &at), Err(expected.into()));
}
