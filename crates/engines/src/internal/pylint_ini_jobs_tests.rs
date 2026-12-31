// codechi:test zut
use crate::pylint_ini_jobs::pylint_ini_jobs;
use std::path::Path;

#[test]
fn pylint_ini_jobs_cases() {
    for (path, ini, expected) in [
        ("lint.rc", "\u{feff}[MAIN]\r\n JoBs : 2 ; workers\r\n", Some("2")),
        (".pylintrc", "[MASTER]\njobs = 8 # pool\n[REPORTS]\nreports=no", Some("8")),
        ("worker.ini", "[MAIN]\njobs=2\n[other]\nJOBS:8", Some("8")),
        ("worker.ini", "[MAIN]\nignore=path,\n  jobs=8\n# jobs=2", None),
        ("worker.ini", "[MAIN]\njobs=\n  2\n", Some("\n2")),
        ("worker.ini", "[MAIN]\njobs=2#not-an-inline-comment", Some("2#not-an-inline-comment")),
        ("worker.ini", "[MAIN]\njobs=2\nJOBS=8", None),
        ("worker.ini", "[MAIN]\njobs=2\n[MAIN]\njobs=8", None),
        ("worker.ini", "jobs=8\n[MAIN]\njobs=2", None),
        ("worker.ini", "[MAIN]\njobs=2\nbroken option", None),
        ("setup.cfg", "[other]\njobs=8\n[pylint.main]\njobs=2\n[build]\njobs=8", Some("2")),
        ("tox.ini", "[pylint]\njobs=8\n[testenv]\njobs=2", Some("8")),
        ("tox.ini", "[MAIN]\njobs=2\n[Pylint]\njobs=8", None),
        ("worker.ini", "[DEFAULT]\njobs=2", None),
        ("worker.ini", "[MAIN]\njobs=2\n[DEFAULT]\njobs=8\n[REPORTS]", Some("8")),
        ("worker.ini", "[DEFAULT]\njobs=%(LIMIT)s\n[MAIN]\nlimit=2", Some("2")),
        ("worker.ini", "[MAIN]\njobs=%(limit)s\nlimit=%(jobs)s", None),
        ("worker.ini", "[MAIN]\njobs=8\nmsg-template=100%%", Some("8")),
    ] {
        assert_eq!(pylint_ini_jobs(Path::new(path), ini).as_deref(), expected, "{path}: {ini:?}");
    }
}
