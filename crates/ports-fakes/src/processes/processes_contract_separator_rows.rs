use super::ProcessesScenario;
use ports::{Cmd, Output, PathEnv, ProcError, Processes};
use std::path::Path;

pub(super) fn separator_rows(processes: &impl Processes, scenario: &ProcessesScenario, folder: &Path) {
    let Some(name) = folder.file_name() else {
        panic!("contract: folder needs a name");
    };
    #[cfg(windows)]
    let file = &format!("{}{}", scenario.program, scenario.extension);
    #[cfg(not(windows))]
    let file = &scenario.program;
    let env = PathEnv::default();
    let cmd = Cmd {
        cwd: Some(folder.to_owned()),
        stdin: b"dot-dot\n".to_vec(),
        ..Cmd::new(Path::new("..").join(name).join(file))
    };
    assert_eq!(
        processes.run(&cmd, &env).ok(),
        Some(Output { code: Some(scenario.exit_code), stdout: b"dot-dot\n".to_vec(), stderr: Vec::new() }),
        "run: resolve .. from child cwd and echo stdin"
    );

    let cmd = Cmd::new(folder.join("..").join(name).join(file));
    assert_eq!(
        processes.run(&cmd, &env).ok().and_then(|out| out.code),
        Some(scenario.exit_code),
        "run: resolve .. in an absolute path without cwd"
    );

    let plain = folder.join(&scenario.plain_file).join(file);
    assert!(
        matches!(processes.run(&Cmd::new(&plain), &env),
            Err(ProcError::NotFound { program }) if program == plain.as_os_str()),
        "run: NotFound must name the program below a plain file: {plain:?}"
    );

    #[cfg(unix)]
    {
        let locked = folder.join(&scenario.locked_folder).join(file);
        assert!(
            matches!(processes.run(&Cmd::new(&locked), &env),
                Err(ProcError::Spawn { program, io }) if program == locked.as_os_str()
                    && io.kind() == std::io::ErrorKind::PermissionDenied),
            "run: Spawn must name {locked:?} and report permission denied"
        );
    }

    #[cfg(windows)]
    {
        let bare = folder.join(&scenario.program);
        assert!(
            matches!(processes.run(&Cmd::new(&bare), &env),
                Err(ProcError::NotFound { program }) if program == bare.as_os_str()),
            "run: a full path without its extension is NotFound: {bare:?}"
        );
        let exe = folder.join(&scenario.exe_only);
        assert!(
            matches!(processes.run(&Cmd::new(&exe), &env),
                Err(ProcError::NotFound { program }) if program == exe.as_os_str()),
            "run: a full path without .exe is NotFound: {exe:?}"
        );
    }
}
