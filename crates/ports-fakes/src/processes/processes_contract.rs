use super::ProcessesScenario;
use ports::{Cmd, Output, PathEnv, ProcError, Processes};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub fn processes_contract<P: Processes>(make: impl FnOnce(&ProcessesScenario) -> (P, PathBuf)) {
    let scenario = ProcessesScenario {
        program: "echo-back".into(),
        #[cfg(windows)]
        extension: ".CMD".into(),
        exit_code: 3,
        plain_file: "plain.txt".into(),
    };
    let (processes, folder) = make(&scenario);
    let env = PathEnv { path: Some(folder.clone().into_os_string()), pathext: None };
    let name = OsStr::new(&scenario.program);
    let Some(path) = processes.which(name, &env) else {
        panic!("which must find {name:?} on PATH");
    };
    assert_eq!(path.parent(), Some(folder.as_path()), "which: executable folder");
    assert_eq!(path.file_stem(), Some(name), "which: executable stem");
    for missing in ["no-such-program", scenario.plain_file.as_str(), ""] {
        assert_eq!(processes.which(OsStr::new(missing), &env), None, "which: {missing:?}");
    }
    assert_eq!(processes.which(name, &PathEnv::default()), None, "which: absent PATH");
    let relative = PathEnv { path: Some("relative-dir".into()), pathext: None };
    assert_eq!(processes.which(name, &relative), None, "which: relative PATH");

    assert_eq!(processes.which_in_dir(&folder, name, &env).as_ref(), Some(&path), "which_in_dir: {name:?}");
    assert_eq!(processes.which_in_dir(Path::new("relative"), name, &env), None, "which_in_dir: relative folder");
    for invalid in ["", "a/b", scenario.plain_file.as_str()] {
        assert_eq!(processes.which_in_dir(&folder, OsStr::new(invalid), &env), None, "which_in_dir: {invalid:?}");
    }

    let cmd = Cmd { stdin: b"hello\n".to_vec(), ..Cmd::new(name) };
    assert_eq!(
        processes.run(&cmd, &env).ok(),
        Some(Output { code: Some(scenario.exit_code), stdout: b"hello\n".to_vec(), stderr: Vec::new() }),
        "run: echo stdin and return nonzero exit status"
    );
    assert!(
        matches!(processes.run(&Cmd::new("no-such-program"), &env),
            Err(ProcError::NotFound { program }) if program == "no-such-program"),
        "run: NotFound must name the missing program"
    );
    let Ok(output) = processes.run(&Cmd::new(&path), &PathEnv::default()) else {
        panic!("run: full path must work without PATH");
    };
    assert_eq!(output.code, Some(scenario.exit_code), "run: full path exit status");
    assert!(output.stdout.is_empty(), "run: full path with empty stdin");

    let removed = Cmd { env_remove: vec!["PATH".into()], ..Cmd::new(name) };
    assert!(
        matches!(processes.run(&removed, &env), Err(ProcError::NotFound { program }) if program == name),
        "run: removed PATH"
    );
    let overridden = Cmd {
        env: vec![("PATH".into(), folder.clone().into_os_string())],
        stdin: b"override\n".to_vec(),
        ..Cmd::new(name)
    };
    assert_eq!(
        processes.run(&overridden, &PathEnv::default()).ok(),
        Some(Output { code: Some(scenario.exit_code), stdout: b"override\n".to_vec(), stderr: Vec::new() }),
        "run: PATH override"
    );
    let missing = folder.join("no-such-program");
    assert!(
        matches!(processes.run(&Cmd::new(&missing), &PathEnv::default()),
            Err(ProcError::NotFound { program }) if program == missing.as_os_str()),
        "run: missing full path"
    );

    #[cfg(windows)]
    {
        let file = format!("{}{}", scenario.program, scenario.extension);
        assert_eq!(path.file_name(), Some(OsStr::new(&file)), "which: default PATHEXT");
        assert_eq!(processes.which(OsStr::new(&file), &env), Some(path), "which: explicit extension");
        let only_exe = PathEnv { path: Some(folder.clone().into_os_string()), pathext: Some(".EXE".into()) };
        assert_eq!(processes.which(name, &only_exe), None, "which: EXE only");
        assert_eq!(processes.which_in_dir(&folder, name, &only_exe), None, "which_in_dir: EXE only");
        assert!(
            matches!(processes.run(&Cmd::new(name), &only_exe), Err(ProcError::NotFound { program }) if program == name),
            "run: EXE only"
        );
    }
}
