// codechi:test zit
#![cfg(windows)]

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use host::SystemClock;
use procio::{run, Cmd, ProcError};

const STUB: &str = "@echo off\r\necho ran\r\necho ran>marker.txt\r\nexit /b 7\r\n";

fn scratch(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("procio-zitw-{}-{test}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    dir
}

fn cmd(body: &str) -> Cmd {
    let mut args = vec![OsString::from("/d"), OsString::from("/c")];
    args.extend(body.split(' ').map(OsString::from));
    Cmd { args, ..Cmd::new("cmd") }
}

#[test]
fn exit_codes_are_answers() {
    for (body, code) in [("exit 0", 0), ("exit 3", 3)] {
        let out = run(&cmd(body), &SystemClock::default()).unwrap();
        assert_eq!(out.code, Some(code), "{body}");
        if code == 0 {
            assert!(out.stdout.is_empty());
            assert!(out.stderr.is_empty());
        }
    }
}

#[test]
fn missing_cwd_with_existing_program_is_spawn() {
    let cwd = std::env::temp_dir().join(format!("procio-zitw-{}-missing-cwd", std::process::id()));
    let result = run(&Cmd { cwd: Some(cwd), ..cmd("exit 0") }, &SystemClock::default());
    match result {
        Err(ProcError::Spawn { program, .. }) => assert_eq!(program, OsString::from("cmd")),
        other => panic!("expected Spawn, got {other:?}"),
    }
}

#[test]
fn stdin_is_read_by_findstr() {
    let out = run(
        &Cmd {
            args: vec!["/R".into(), ".".into()],
            stdin: b"hello\r\nprocio\r\n".to_vec(),
            ..Cmd::new("findstr")
        },
        &SystemClock::default(),
    )
    .unwrap();
    assert_eq!(out.code, Some(0));
    let stdout: Vec<u8> = out.stdout.into_iter().filter(|byte| *byte != b'\r').collect();
    assert_eq!(stdout, b"hello\nprocio\n");
}

#[test]
fn large_output_on_both_pipes_does_not_deadlock() {
    const STDOUT_TEXT: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGH";
    const STDERR_TEXT: &str = "ZYXWVUTSRQPONMLKJIHGFEDCBAZYXWVUTSRQPONMLKJIHGFEDCBAZYXWVUTS";
    const PIPE_BYTES: usize = 2000 * (60 + 2);
    assert_eq!(STDOUT_TEXT.len(), 60);
    assert_eq!(STDERR_TEXT.len(), 60);
    let stdout_loop = format!("(for /L %i in (1,1,2000) do @echo {STDOUT_TEXT})");
    let stderr_loop = format!("(for /L %i in (1,1,2000) do @echo {STDERR_TEXT})");
    let body = format!("{stdout_loop}&{stderr_loop}1>&2");
    let out = run(
        &Cmd {
            timeout: Some(Duration::from_secs(120)),
            ..cmd(&body)
        },
        &SystemClock::default(),
    )
    .unwrap();
    assert_eq!(out.code, Some(0));
    assert_eq!(out.stdout.len(), PIPE_BYTES);
    assert_eq!(out.stderr.len(), PIPE_BYTES);
    assert_eq!(first_line(&out.stdout), STDOUT_TEXT.as_bytes());
    assert_eq!(first_line(&out.stderr), STDERR_TEXT.as_bytes());
}

fn first_line(bytes: &[u8]) -> Vec<u8> {
    let line = bytes.split(|byte| *byte == b'\n').next().unwrap_or_default();
    line.iter().copied().filter(|byte| *byte != b'\r').collect()
}

#[test]
fn cwd_env_add_and_env_remove_apply() {
    assert!(std::env::var_os("USERNAME").is_some(), "the test process must have USERNAME");
    let dir = scratch("cwd-env");
    let result = run(
        &Cmd {
            cwd: Some(dir.clone()),
            env: vec![("PROCIO_TEST_A".into(), "yes".into())],
            env_remove: vec!["USERNAME".into()],
            ..cmd("cd&echo %PROCIO_TEST_A%&echo %USERNAME%")
        },
        &SystemClock::default(),
    );
    let actual_cwd = result.as_ref().ok().and_then(|out| {
        let text = String::from_utf8_lossy(&out.stdout);
        text.lines().next().and_then(|line| fs::canonicalize(Path::new(line)).ok())
    });
    let expected_cwd = fs::canonicalize(&dir).unwrap();
    fs::remove_dir_all(&dir).unwrap();
    let out = result.unwrap();
    assert_eq!(out.code, Some(0));
    let text = String::from_utf8_lossy(&out.stdout).replace('\r', "");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(actual_cwd, Some(expected_cwd));
    assert_eq!(lines[1], "yes");
    assert_eq!(lines[2], "%USERNAME%");
}

#[test]
fn timeout_kills_cmd() {
    let dir = scratch("timeout-cmd");
    let image = format!("procio-loop-{}.exe", std::process::id());
    fs::copy(std::env::var_os("ComSpec").unwrap(), dir.join(&image)).unwrap();
    let after = Duration::from_secs(3);
    let result = run(
        &Cmd {
            args: cmd("for /L %i in (1,1,2147483647) do @rem").args,
            timeout: Some(after),
            ..Cmd::new(dir.join(&image))
        },
        &SystemClock::default(),
    );
    let gone = wait_gone(&image);
    if gone != Ok(true) {
        Command::new("taskkill").args(["/F", "/T", "/IM", &image]).output().unwrap();
        let _ = wait_gone(&image);
    }
    fs::remove_dir_all(&dir).unwrap();
    match result {
        Err(ProcError::TimedOut { program, after: actual }) => {
            assert_eq!(program, dir.join(&image).into_os_string());
            assert_eq!(actual, after);
        }
        other => panic!("expected TimedOut, got {other:?}"),
    }
    assert_eq!(gone, Ok(true), "child {image} still running after TimedOut");
}

fn is_gone(image: &str) -> Result<bool, String> {
    let filter = format!("IMAGENAME eq {image}");
    let out = Command::new("tasklist").args(["/FI", &filter, "/NH", "/FO", "CSV"]).output().unwrap();
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!("tasklist failed with {}: {}", out.status, stderr.trim()));
    }
    Ok(!String::from_utf8_lossy(&out.stdout).to_ascii_lowercase().contains(&image.to_ascii_lowercase()))
}

fn wait_gone(image: &str) -> Result<bool, String> {
    let give_up = Instant::now() + Duration::from_secs(30);
    loop {
        if is_gone(image)? {
            return Ok(true);
        }
        if Instant::now() >= give_up {
            return Ok(false);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn timeout_kills_a_grandchild_holding_stdout() {
    let dir = scratch("timeout-grandchild");
    let image = format!("procio-grand-{}.exe", std::process::id());
    fs::copy(std::env::var_os("ComSpec").unwrap(), dir.join(&image)).unwrap();
    let body = format!("start /b .\\{image} /d /c ping -n 300 127.0.0.1");
    let result = run(
        &Cmd {
            cwd: Some(dir.clone()),
            timeout: Some(Duration::from_secs(3)),
            ..cmd(&body)
        },
        &SystemClock::default(),
    );
    let gone = wait_gone(&image);
    if gone != Ok(true) {
        Command::new("taskkill").args(["/F", "/T", "/IM", &image]).output().unwrap();
        let _ = wait_gone(&image);
    }
    fs::remove_dir_all(&dir).unwrap();
    let gone = gone.unwrap_or_else(|err| panic!("cannot tell whether grandchild {image} is gone: {err}"));
    match result {
        Err(ProcError::TimedOut { program, after }) => {
            assert_eq!(program, OsString::from("cmd"));
            assert_eq!(after, Duration::from_secs(3));
        }
        other => panic!("expected TimedOut, got {other:?}"),
    }
    assert!(gone, "grandchild {image} still running after TimedOut");
}

#[test]
fn a_batch_argument_std_refuses_is_spawn() {
    let dir = scratch("batch-argument");
    fs::write(dir.join("stub.cmd"), STUB).unwrap();
    let result = run(
        &Cmd {
            cwd: Some(dir.clone()),
            args: vec!["a\nb".into()],
            ..Cmd::new(dir.join("stub.cmd"))
        },
        &SystemClock::default(),
    );
    let marker_exists = dir.join("marker.txt").exists();
    fs::remove_dir_all(&dir).unwrap();
    match result {
        Err(ProcError::Spawn { program, io }) => {
            assert_eq!(program, dir.join("stub.cmd").into_os_string());
            assert_eq!(io.kind(), std::io::ErrorKind::InvalidInput);
        }
        other => panic!("expected Spawn, got {other:?}"),
    }
    assert!(!marker_exists);
}

#[test]
fn pathext_resolves_a_stub_through_run() {
    let dir = scratch("pathext-run");
    fs::write(dir.join("stub.cmd"), STUB).unwrap();
    let result = run(
        &Cmd {
            cwd: Some(dir.clone()),
            env: vec![("PATH".into(), dir.clone().into_os_string())],
            ..Cmd::new("stub")
        },
        &SystemClock::default(),
    );
    let marker_exists = dir.join("marker.txt").exists();
    fs::remove_dir_all(&dir).unwrap();
    let out = result.unwrap();
    assert_eq!(out.code, Some(7));
    let stdout: Vec<u8> = out.stdout.into_iter().filter(|byte| *byte != b'\r').collect();
    assert_eq!(stdout, b"ran\n");
    assert!(marker_exists);
}

#[test]
fn bare_name_never_runs_a_stub_from_cwd() {
    let empty = scratch("empty-path");
    let mut results = Vec::new();
    for (name, prefix) in [("empty-folder", ""), ("empty-entry-first", ";")] {
        let dir = scratch(name);
        fs::write(dir.join("stub.cmd"), STUB).unwrap();
        let mut path = OsString::from(prefix);
        path.push(&empty);
        let result = run(
            &Cmd {
                cwd: Some(dir.clone()),
                env: vec![("PATH".into(), path)],
                ..Cmd::new("stub")
            },
            &SystemClock::default(),
        );
        results.push((name, result, dir.join("marker.txt").exists()));
        fs::remove_dir_all(dir).unwrap();
    }
    fs::remove_dir(empty).unwrap();
    for (name, result, marker_exists) in results {
        match result {
            Err(ProcError::NotFound { program }) => assert_eq!(program, OsString::from("stub"), "{name}"),
            other => panic!("{name}: expected NotFound, got {other:?}"),
        }
        assert!(!marker_exists, "{name}: stub wrote marker.txt");
    }
}
