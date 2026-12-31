// codechi:test zut
use crate::cargo_worker_jobs::cargo_worker_jobs;
use crate::check_host::check_host;
use crate::fake_ports::fake_ports;
use crate::{EnginePorts, EnvVars, HOME_VAR};
use ports::Cmd;
use ports_fakes::FakeFiles;
use std::ffi::OsString;

type Vars = &'static [(&'static str, &'static str)];
type Files = &'static [(&'static str, &'static [u8])];

const PKG: &str = "/repo/pkg/.cargo/config.toml";
const TOP: &str = "/repo/.cargo/config.toml";
const TWO: &[u8] = b"[build]\njobs = 2\n";
const EIGHT: &[u8] = b"[build]\njobs = 8\n";
const NO_JOBS: &[u8] = b"[term]\nquiet = true\n";

#[test]
fn cargo_worker_jobs_cases() {
    let rows: [(&str, Vars, Vars, Files, Option<&str>); 14] = [
        ("explicit 2", &[], &[], &[(PKG, TWO)], Some("2")),
        ("explicit 8", &[], &[], &[(PKG, EIGHT)], Some("8")),
        ("nearer config wins", &[], &[], &[(PKG, TWO), (TOP, EIGHT)], Some("2")),
        ("config wins over config.toml", &[], &[], &[("/repo/pkg/.cargo/config", EIGHT), (PKG, TWO)], Some("8")),
        ("nearer without jobs falls through", &[], &[], &[(PKG, NO_JOBS), (TOP, EIGHT)], Some("8")),
        ("home from supplied vars", &[("CARGO_HOME", "/cargo")], &[], &[("/cargo/config.toml", TWO)], Some("2")),
        ("command CARGO_HOME over supplied", &[("CARGO_HOME", "/cargo")], &[("CARGO_HOME", "/cmd")],
            &[("/cargo/config.toml", TWO), ("/cmd/config.toml", EIGHT)], Some("8")),
        ("command home over supplied", &[(HOME_VAR, "/home")], &[(HOME_VAR, "/cmd")],
            &[("/home/.cargo/config.toml", TWO), ("/cmd/.cargo/config.toml", EIGHT)], Some("8")),
        ("string setting", &[], &[], &[(PKG, b"[build]\njobs = \"default\"\n")], Some("default")),
        ("no jobs setting", &[], &[], &[(PKG, NO_JOBS)], None),
        ("no config", &[], &[], &[], None),
        ("variable jobs are not config", &[("CARGO_BUILD_JOBS", "3")], &[], &[], None),
        ("unreadable nearer config", &[], &[], &[(PKG, b"\xff\xfe"), (TOP, EIGHT)], None),
        ("unparsable nearer config", &[], &[], &[(PKG, b"[build"), (TOP, EIGHT)], None),
    ];
    for (name, supplied, command, present, expected) in rows {
        let files = present.iter().fold(FakeFiles::new(), |files, (path, text)| files.with_file(path, text));
        let vars = EnvVars(supplied.iter().map(|(n, v)| (n.into(), v.into())).collect());
        let mut cmd = Cmd::new("cargo");
        cmd.cwd = Some("/repo/pkg".into());
        cmd.env = command.iter().map(|(n, v)| (n.into(), v.into())).collect();
        let ports = EnginePorts { files: &files, vars: &vars, ..fake_ports() };
        let found = check_host(ports, None, |host| cargo_worker_jobs(host, &cmd));
        assert_eq!(found, expected.map(OsString::from), "{name}");
    }
    let files = FakeFiles::new().with_file(PKG, TWO);
    let ports = EnginePorts { files: &files, ..fake_ports() };
    let found = check_host(ports, None, |host| cargo_worker_jobs(host, &Cmd::new("cargo")));
    assert_eq!(found, None, "no command cwd");
}
