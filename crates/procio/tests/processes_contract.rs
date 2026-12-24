// codechi:test zit
use ports_fakes::{processes_contract, ProcessesScenario};
use procio::Procio;
use std::fs;
use std::path::{Path, PathBuf};

struct Folder {
    root: PathBuf,
    locked: PathBuf,
}

impl Drop for Folder {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&self.locked, fs::Permissions::from_mode(0o700));
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[cfg(unix)]
fn populate(folder: &Path, scenario: &ProcessesScenario) {
    use std::os::unix::fs::PermissionsExt;

    let script = |name: &str, body: &str| {
        let program = folder.join(name);
        fs::write(&program, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(program, fs::Permissions::from_mode(0o755)).unwrap();
    };
    script(&scenario.program, &format!("/bin/cat\nexit {}", scenario.exit_code));
    script(&scenario.hang, "exec /bin/sleep 30");
    script(&scenario.killed, "kill -KILL $$");
    script(&scenario.to_stderr, "/bin/cat 1>&2");
    fs::set_permissions(folder.join(&scenario.plain_file), fs::Permissions::from_mode(0o644)).unwrap();
}

#[cfg(windows)]
fn populate(folder: &Path, scenario: &ProcessesScenario) {
    let shell = r#"@"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -Command"#;
    let file = |name: &str| folder.join(format!("{name}{}", scenario.extension));
    for (name, stream, code) in [
        (&scenario.program, "Output", scenario.exit_code),
        (&scenario.to_stderr, "Error", 0),
    ] {
        let script = format!(
            "{shell} \"[Console]::OpenStandardInput().CopyTo([Console]::OpenStandard{stream}())\"\r\n@exit /b {code}\r\n"
        );
        fs::write(file(name), script).unwrap();
    }
    fs::write(file(&scenario.hang), format!("{shell} \"Start-Sleep -Seconds 30\"\r\n")).unwrap();
    fs::write(folder.join(format!("{}.exe", scenario.exe_only)), b"").unwrap();
}

#[test]
fn procio_obeys_processes_contract() {
    let mut guard = None;
    processes_contract(|scenario| {
        let path = std::env::temp_dir().join(format!("procio-contract-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let fixture = guard.insert(Folder { locked: path.join(&scenario.locked_folder), root: path });
        let folder = fixture.root.canonicalize().unwrap();
        fs::create_dir(&fixture.locked).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let probe = fixture.locked.join(&scenario.program);
            fs::write(&probe, b"").unwrap();
            fs::set_permissions(&fixture.locked, fs::Permissions::from_mode(0o000)).unwrap();
            assert!(fs::metadata(probe).is_err(), "contract needs a non-root user");
        }
        fs::write(folder.join(&scenario.plain_file), b"").unwrap();
        populate(&folder, scenario);
        (Procio(host::SystemClock::default()), folder)
    });
}
