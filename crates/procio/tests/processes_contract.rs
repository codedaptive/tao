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

    let program = folder.join(&scenario.program);
    fs::write(&program, format!("#!/bin/sh\n/bin/cat\nexit {}\n", scenario.exit_code)).unwrap();
    fs::set_permissions(program, fs::Permissions::from_mode(0o755)).unwrap();
    fs::set_permissions(folder.join(&scenario.plain_file), fs::Permissions::from_mode(0o644)).unwrap();
}

#[cfg(windows)]
fn populate(folder: &Path, scenario: &ProcessesScenario) {
    let script = format!(
        "@\"%SystemRoot%\\System32\\WindowsPowerShell\\v1.0\\powershell.exe\" -NoProfile -NonInteractive -Command \"[Console]::OpenStandardInput().CopyTo([Console]::OpenStandardOutput())\"\r\n@exit /b {}\r\n",
        scenario.exit_code
    );
    fs::write(folder.join(format!("{}{}", scenario.program, scenario.extension)), script).unwrap();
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
