// codechi:test zut
use crate::check_host::check_host;
use crate::fake_ports::fake_ports;
use crate::pylint_worker_jobs::pylint_worker_jobs;
use crate::{EnginePorts, EnvVars};
use ports::Cmd;
use ports_fakes::FakeFiles;
use std::ffi::OsString;
use std::path::Path;

#[test]
fn pylint_worker_jobs_cases() {
    let cwd = Path::new("project").join("pkg");
    let vars = EnvVars(vec![(crate::HOME_VAR.into(), "user".into())]);
    let files = FakeFiles::new()
        .with_file("worker.ini", "[MAIN]\njobs=8")
        .with_file(cwd.join("worker.ini"), "[MAIN]\nJOBS=\n  2")
        .with_file(cwd.join("setup.cfg"), "[build]\njobs=8\n[pylint.main]\nignore=cache")
        .with_file(cwd.join(".pylintrc"), "[MAIN]\njobs=8")
        .with_file(cwd.join("user/lint.rc"), "[MAIN]\njobs=8")
        .with_file(cwd.join("child/lint.rc"), "[MAIN]\njobs=2")
        .with_file(cwd.join("pyproject.toml"), "[tool.pylint.main]\njobs=0x08")
        .with_file(cwd.join("bare.toml"), "tool.pylint.jobs = ' 2 '")
        .with_file(cwd.join("both.toml"), "[tool.pylint.z]\njobs=8\n[tool.pylint.a]\njobs=2")
        .with_file(cwd.join("other.toml"), "[tool.other]\njobs=8\n[tool.pylint]\nignore='jobs=2'")
        .with_file(cwd.join("auto.toml"), "[tool.pylint]\nmain = { jobs = 0 }")
        .with_file(cwd.join("unknown.toml"), "[tool.pylint]\njobs='many'");
    let ports = EnginePorts { files: &files, vars: &vars, ..fake_ports() };
    for (args, expected) in [
        ("--rcfile=worker.ini .", Some("2")),
        ("--rcfile=setup.cfg .", None),
        ("--rcfile=pyproject.toml .", Some("8")),
        ("--rcfile=bare.toml .", Some("2")),
        ("--rcfile=both.toml .", Some("2")),
        ("--rcfile=other.toml .", None),
        ("--rcfile=auto.toml .", Some("0")),
        ("--rcfile=unknown.toml .", Some("many")),
        ("--rcfile=~/lint.rc .", Some("8")),
        ("--rcfile=$CONFIG/lint.rc .", Some("2")),
        ("-- --rcfile=worker.ini", None),
        (".", None),
    ] {
        let cmd = Cmd {
            args: args.split_whitespace().map(OsString::from).collect(),
            cwd: Some(cwd.clone()),
            env: vec![("CONFIG".into(), "child".into())],
            ..Cmd::new("pylint")
        };
        let got = check_host(ports, None, |host| pylint_worker_jobs(host, &cmd));
        assert_eq!(got, expected.map(OsString::from), "{args}");
    }
}
