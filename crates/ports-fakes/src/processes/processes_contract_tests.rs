// codechi:test zut
use super::{processes_contract, FakeProcesses};
use ports::Output;
use std::path::PathBuf;

#[test]
fn fake_processes_obey_contract() {
    processes_contract(|scenario| {
        let folder = PathBuf::from(if cfg!(windows) { r"C:\fake\bin" } else { "/fake/bin" });
        #[cfg(windows)]
        let file = |name: &str| folder.join(format!("{name}{}", scenario.extension));
        #[cfg(not(windows))]
        let file = |name: &str| folder.join(name);
        let code = Some(scenario.exit_code);
        let processes = FakeProcesses::new()
            .with_program(file(&scenario.program), move |cmd| {
                Ok(Output { code, stdout: cmd.stdin.clone(), stderr: Vec::new() })
            })
            .with_hang(file(&scenario.hang))
            .with_program(file(&scenario.to_stderr), |cmd| {
                Ok(Output { code: Some(0), stdout: Vec::new(), stderr: cmd.stdin.clone() })
            })
            .with_file(folder.join(&scenario.plain_file))
            .with_unreadable_folder(folder.join(&scenario.locked_folder));
        #[cfg(unix)]
        let processes = processes.with_program(folder.join(&scenario.killed), |_| {
            Ok(Output { code: None, stdout: Vec::new(), stderr: Vec::new() })
        });
        #[cfg(windows)]
        let processes = processes.with_file(folder.join(format!("{}.exe", scenario.exe_only)));
        (processes, folder)
    });
}
