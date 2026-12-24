// codechi:test zut
use super::{processes_contract, FakeProcesses};
use ports::Output;
use std::path::PathBuf;

#[test]
fn fake_processes_obey_contract() {
    processes_contract(|scenario| {
        let folder = PathBuf::from(if cfg!(windows) { r"C:\fake\bin" } else { "/fake/bin" });
        #[cfg(windows)]
        let file = format!("{}{}", scenario.program, scenario.extension);
        #[cfg(not(windows))]
        let file = &scenario.program;
        let code = Some(scenario.exit_code);
        let processes = FakeProcesses::new()
            .with_program(folder.join(file), move |cmd| {
                Ok(Output { code, stdout: cmd.stdin.clone(), stderr: Vec::new() })
            })
            .with_file(folder.join(&scenario.plain_file))
            .with_unreadable_folder(folder.join(&scenario.locked_folder));
        #[cfg(windows)]
        let processes = processes.with_file(folder.join(format!("{}.exe", scenario.exe_only)));
        (processes, folder)
    });
}
