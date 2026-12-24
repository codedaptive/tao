// codechi:test zit

use std::ffi::OsString;
use std::fs;
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
#[cfg(unix)]
use std::process::{Command, Stdio};
#[cfg(unix)]
use std::time::{Duration, Instant};

use host::SystemClock;
use procio::{run, which, Cmd, ProcError};

const MISSING: &str = "procio-no-such-program-zit";

fn scratch(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("procio-zit-{}-{test}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    dir
}

#[cfg(unix)]
fn sh(script: &str) -> Cmd {
    Cmd { args: vec!["-c".into(), script.into()], ..Cmd::new("sh") }
}

#[cfg(unix)]
#[test]
fn a_bare_name_keeps_the_callers_name_as_argument_zero() {
    let out = run(&sh("printf %s \"$0\""), &SystemClock::default()).unwrap();
    assert_eq!(out.stdout, b"sh");
}

#[cfg(unix)]
#[test]
fn an_untimed_child_stays_in_the_callers_process_group() {
    let expected = Command::new("ps")
        .args(["-o", "pgid=", "-p", &std::process::id().to_string()])
        .output()
        .unwrap();
    let expected = String::from_utf8(expected.stdout).unwrap();
    let out = run(&sh("ps -o pgid= -p $$"), &SystemClock::default()).unwrap();
    assert_eq!(out.code, Some(0));
    assert!(!expected.trim().is_empty());
    assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), expected.trim());
}

#[cfg(unix)]
#[test]
fn an_untimed_run_waits_while_a_pipe_stays_open() {
    let out = run(&sh("(sleep 1; echo late) & exit 0"), &SystemClock::default()).unwrap();
    assert_eq!(out.code, Some(0));
    assert_eq!(out.stdout, b"late\n");
}

#[cfg(unix)]
#[test]
fn arguments_reach_the_child_unchanged() {
    const ARGUMENT: &str = "a b;c|d&e$(f)`g`'h\"i*j?k<l>m\\n\nlast $HOME";
    let mut cmd = sh("printf %s \"$1\"");
    cmd.args.extend(["x".into(), ARGUMENT.into()]);
    let out = run(&cmd, &SystemClock::default()).unwrap();
    assert_eq!(out.code, Some(0));
    assert_eq!(out.stdout, ARGUMENT.as_bytes());
}

#[test]
fn arguments_reach_a_program_unexpanded() {
    const PAYLOAD: [&str; 8] = [
        "$PROCIO_ZIT_X",
        "%PROCIO_ZIT_X%",
        "x; echo ran > marker",
        "x && echo ran > marker",
        "x | echo ran > marker",
        "x & echo ran > marker",
        "`echo ran > marker`",
        "$(echo ran > marker)",
    ];
    if std::env::var_os("PROCIO_ZIT_ARGS_CHILD").is_some() {
        println!("\nprocio-zit-args:{:?}", std::env::args_os().skip(1).collect::<Vec<_>>());
        return;
    }
    let dir = scratch("unexpanded");
    let args: Vec<OsString> =
        ["--exact", "arguments_reach_a_program_unexpanded", "--nocapture", "--test-threads=1"]
            .into_iter()
            .chain(PAYLOAD)
            .map(OsString::from)
            .collect();
    let expected = format!("procio-zit-args:{args:?}");
    let result = run(
        &Cmd {
            args,
            cwd: Some(dir.clone()),
            env: vec![
                ("PROCIO_ZIT_ARGS_CHILD".into(), "1".into()),
                ("PROCIO_ZIT_X".into(), "expanded".into()),
            ],
            ..Cmd::new(std::env::current_exe().unwrap())
        },
        &SystemClock::default(),
    );
    let marker_exists = dir.join("marker").exists();
    fs::remove_dir_all(&dir).unwrap();
    let out = result.unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.code, Some(0), "stdout: {stdout}\nstderr: {stderr}");
    assert!(
        stdout.lines().any(|line| line.trim_end_matches('\r') == expected),
        "expected the line {expected}\nstdout: {stdout}\nstderr: {stderr}"
    );
    assert!(!marker_exists, "a second command ran");
}

#[cfg(unix)]
#[test]
fn an_untouched_path_is_inherited() {
    let expected = std::env::var_os("PATH").unwrap();
    let out = run(&sh("printf %s \"$PATH\""), &SystemClock::default()).unwrap();
    assert_eq!(out.code, Some(0));
    assert_eq!(out.stdout, expected.as_os_str().as_bytes());
}

#[cfg(unix)]
#[test]
fn true_exits_zero_with_empty_output() {
    let out = run(&Cmd::new("true"), &SystemClock::default()).unwrap();
    assert_eq!(out.code, Some(0));
    assert_eq!(out.stdout, b"");
    assert_eq!(out.stderr, b"");
}

#[test]
fn missing_program_on_path_is_not_found() {
    match run(&Cmd::new(MISSING), &SystemClock::default()) {
        Err(ProcError::NotFound { program }) => assert_eq!(program, OsString::from(MISSING)),
        other => panic!("expected NotFound, got {other:?}"),
    }
}

#[cfg(unix)]
#[test]
fn empty_path_entry_does_not_run_cwd_executable() {
    use std::os::unix::fs::PermissionsExt;

    let dir = scratch("empty_path_entry");
    let name = format!("procio-zit-cwd-trap-{}", std::process::id());
    let executable = dir.join(&name);
    let marker = dir.join("marker");
    fs::write(&executable, "#!/bin/sh\nprintf ran > \"$PROCIO_ZIT_MARKER\"\n").unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
    let result = run(
        &Cmd {
            cwd: Some(dir.clone()),
            env: vec![
                ("PATH".into(), ":/usr/bin:/bin".into()),
                ("PROCIO_ZIT_MARKER".into(), marker.clone().into()),
            ],
            ..Cmd::new(&name)
        },
        &SystemClock::default(),
    );
    let marker_exists = marker.exists();
    fs::remove_dir_all(&dir).unwrap();
    assert!(
        matches!(&result, Err(ProcError::NotFound { program }) if program == &OsString::from(&name)),
        "expected NotFound for {name}, got {result:?}; marker exists: {marker_exists}"
    );
    assert!(!marker_exists, "the cwd executable ran");
}

#[cfg(unix)]
#[test]
fn missing_cwd_with_existing_program_is_spawn() {
    let cwd = std::env::temp_dir().join(format!("procio-zit-{}-missing-cwd", std::process::id()));
    match run(&Cmd { cwd: Some(cwd), ..Cmd::new("true") }, &SystemClock::default()) {
        Err(ProcError::Spawn { program, .. }) => assert_eq!(program, OsString::from("true")),
        other => panic!("expected Spawn, got {other:?}"),
    }
}

#[cfg(unix)]
#[test]
fn large_output_on_both_pipes_does_not_deadlock() {
    let cmd = Cmd {
        timeout: Some(Duration::from_secs(120)),
        ..sh("head -c 1048576 /dev/zero; head -c 1048576 /dev/zero >&2")
    };
    let out = run(&cmd, &SystemClock::default()).unwrap();
    assert_eq!(out.code, Some(0));
    assert_eq!(out.stdout.len(), 1_048_576);
    assert_eq!(out.stderr.len(), 1_048_576);
}

#[cfg(unix)]
#[test]
fn timeout_kills_and_reaps_the_child() {
    let dir = scratch("timeout_kills_and_reaps");
    let pid_file = dir.join("pid");
    let script = format!("echo $$ > '{}'; exec sleep 30", pid_file.display());
    let cmd = Cmd { timeout: Some(Duration::from_secs(5)), ..sh(&script) };
    let result = run(&cmd, &SystemClock::default());
    let pid = fs::read_to_string(&pid_file).unwrap().trim().to_string();
    fs::remove_dir_all(&dir).unwrap();
    match result {
        Err(ProcError::TimedOut { program, after }) => {
            assert_eq!(program, OsString::from("sh"));
            assert_eq!(after, Duration::from_secs(5));
        }
        other => panic!("expected TimedOut, got {other:?}"),
    }
    let alive = Command::new("kill").args(["-0", &pid]).stderr(Stdio::null()).status().unwrap();
    assert!(!alive.success(), "child {pid} still exists after TimedOut");
}

#[cfg(unix)]
fn is_gone(pid: &str) -> bool {
    let out = Command::new("ps").args(["-o", "stat=", "-p", pid]).output().unwrap();
    let stat = String::from_utf8_lossy(&out.stdout);
    !out.status.success() || stat.trim().is_empty() || stat.trim_start().starts_with('Z')
}

#[cfg(unix)]
#[test]
fn timeout_kills_a_grandchild_holding_stdout() {
    let dir = scratch("timeout_kills_a_grandchild");
    let pid_file = dir.join("pid");
    let script = format!("(trap '' TERM; exec sleep 300) & echo $! > '{}'; exit 0", pid_file.display());
    let cmd = Cmd { timeout: Some(Duration::from_secs(3)), ..sh(&script) };
    let result = run(&cmd, &SystemClock::default());
    let pid = fs::read_to_string(&pid_file).unwrap().trim().to_string();
    let give_up = Instant::now() + Duration::from_secs(30);
    let gone = loop {
        if is_gone(&pid) {
            break true;
        }
        if Instant::now() >= give_up {
            break false;
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    if !gone {
        Command::new("kill").args(["-KILL", &pid]).status().unwrap();
    }
    fs::remove_dir_all(&dir).unwrap();
    match result {
        Err(ProcError::TimedOut { program, after }) => {
            assert_eq!(program, OsString::from("sh"));
            assert_eq!(after, Duration::from_secs(3));
        }
        other => panic!("expected TimedOut, got {other:?}"),
    }
    assert!(gone, "grandchild {pid} still running after TimedOut");
}

#[cfg(unix)]
#[test]
fn a_failed_group_kill_still_times_out() {
    let dir = scratch("failed_group_kill");
    let sleep_file = dir.join("sleep_pid");
    let sh_file = dir.join("sh_pid");
    let script = format!(
        "if command -v setsid >/dev/null 2>&1; then setsid sleep 300 & else set -m; sleep 300 & fi; \
         echo $! > '{}'; echo $$ > '{}'; exit 0",
        sleep_file.display(),
        sh_file.display()
    );
    let cmd = Cmd { timeout: Some(Duration::from_secs(3)), ..sh(&script) };
    let result = run(&cmd, &SystemClock::default());
    let sh_pid = fs::read_to_string(sh_file);
    let observations = fs::read_to_string(sleep_file).map(|pid| {
        let pid = pid.trim();
        let group = Command::new("ps").args(["-o", "pgid=", "-p", pid]).output();
        let running = !is_gone(pid);
        let killed = Command::new("kill").args(["-KILL", pid]).status();
        (group, running, killed)
    });
    let removed = fs::remove_dir_all(&dir);
    let (group, running, killed) = observations.unwrap();
    let pgid = String::from_utf8(group.unwrap().stdout).unwrap();
    assert!(
        !pgid.trim().is_empty() && pgid.trim() != sh_pid.unwrap().trim(),
        "the sleep must be in a group of its own"
    );
    match result {
        Err(ProcError::TimedOut { program, after }) => {
            assert_eq!(program, OsString::from("sh"));
            assert_eq!(after, Duration::from_secs(3));
        }
        other => panic!("expected TimedOut, got {other:?}"),
    }
    assert!(running, "the group kill must have missed the sleep");
    assert!(killed.unwrap().success(), "failed to kill the sleep during cleanup");
    removed.unwrap();
}

#[cfg(unix)]
#[test]
fn cwd_env_add_and_env_remove_apply() {
    let dir = scratch("cwd_env");
    let cmd = Cmd {
        cwd: Some(dir.clone()),
        env: vec![("PROCIO_TEST_A".into(), "yes".into())],
        env_remove: vec!["HOME".into()],
        ..sh(r#"pwd -P; echo "$PROCIO_TEST_A"; echo "${HOME-unset}""#)
    };
    let result = run(&cmd, &SystemClock::default());
    let real = fs::canonicalize(&dir).unwrap();
    fs::remove_dir_all(&dir).unwrap();
    let out = result.unwrap();
    assert_eq!(out.code, Some(0));
    let expected = format!("{}\nyes\nunset\n", real.display());
    assert_eq!(String::from_utf8(out.stdout).unwrap(), expected);
}

#[cfg(unix)]
#[test]
fn which_finds_sh() {
    let found = which("sh").unwrap();
    assert_eq!(found.file_name().unwrap(), "sh");
    assert!(found.exists());
}

#[test]
fn which_misses_an_absent_program() {
    assert_eq!(which(MISSING), None);
}
