// codechi:test zut
use super::shellcheck_version;
use ports::Output;

fn out(code: i32, stdout: &[u8]) -> Output {
    Output { code: Some(code), stdout: stdout.to_vec(), stderr: Vec::new() }
}

#[test]
fn the_first_version_line_is_read() {
    for (label, stdout, expected) in [
        ("real probe", include_bytes!("fixtures/version.txt").as_slice(), "0.11.0"),
        ("indented version", b"  version: 0.10.0\nversion: 0.11.0\n", "0.10.0"),
    ] {
        assert_eq!(shellcheck_version(&out(0, stdout)).as_deref(), Some(expected), "{label}");
    }
}

#[test]
fn a_probe_that_did_not_exit_0_gives_none() {
    assert_eq!(shellcheck_version(&out(1, include_bytes!("fixtures/version.txt"))), None);
}

#[test]
fn stdout_with_no_version_line_gives_none() {
    assert_eq!(shellcheck_version(&out(0, b"ShellCheck - shell script analysis tool\nlicense: GPLv3\n")), None);
}

#[test]
fn an_empty_version_gives_none() {
    for stdout in ["version:   \n", "version:   \nversion: 0.11.0\n"] {
        assert_eq!(shellcheck_version(&out(0, stdout.as_bytes())), None, "{stdout:?}");
    }
}
