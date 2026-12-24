use super::ProcessesScenario;
use ports::{Cmd, Output, PathEnv, ProcError, Processes};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub fn processes_contract<P: Processes>(make: impl FnOnce(&ProcessesScenario) -> (P, PathBuf)) {
    let scenario = ProcessesScenario {
        program: "echo-back".into(),
        hang: "hang".into(),
        #[cfg(unix)]
        killed: "killed".into(),
        to_stderr: "to-stderr".into(),
        #[cfg(windows)]
        extension: ".CMD".into(),
        #[cfg(windows)]
        exe_only: "exe-only".into(),
        exit_code: 3,
        plain_file: "plain.txt".into(),
        locked_folder: "locked".into(),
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
    assert_eq!(processes.which_in_dir(&folder.join("missing"), name, &env), None, "which_in_dir: missing folder");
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

    path_rows(&processes, &scenario, &folder, &env);
    super::processes_contract_separator_rows::separator_rows(&processes, &scenario, &folder);
    super::processes_contract_outcome_rows::outcome_rows(&processes, &scenario, &env);

    #[cfg(windows)]
    {
        let file = format!("{}{}", scenario.program, scenario.extension);
        let lower = PathEnv { path: env.path.clone(), pathext: Some(".cmd".into()) };
        assert_eq!(processes.which(name, &lower), Some(folder.join(format!("{}.cmd", scenario.program))),
            "which: return the spelling tried with lowercase PATHEXT");
        let cmd = Cmd { stdin: b"case\n".to_vec(), ..Cmd::new(name) };
        assert_eq!(processes.run(&cmd, &lower).ok(),
            Some(Output { code: Some(scenario.exit_code), stdout: b"case\n".to_vec(), stderr: Vec::new() }),
            "run: lowercase PATHEXT finds uppercase script");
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

fn path_rows(processes: &impl Processes, scenario: &ProcessesScenario, folder: &Path, env: &PathEnv) {
    let plain = folder.join(&scenario.plain_file);
    for target in [plain.as_path(), folder] {
        let Err(ProcError::Spawn { program, io: _io }) = processes.run(&Cmd::new(target), &PathEnv::default()) else {
            panic!("run: existing {target:?} must fail as Spawn");
        };
        assert_eq!(program, target.as_os_str(), "run: Spawn must name {target:?}");
        #[cfg(unix)]
        assert_eq!(_io.kind(), std::io::ErrorKind::PermissionDenied, "run: permission denied for {target:?}");
    }
    assert_eq!(processes.which(plain.as_os_str(), env), cfg!(windows).then_some(plain),
        "which: plain file by full path");

    #[cfg(windows)]
    let file = format!("{}{}", scenario.program, scenario.extension);
    #[cfg(not(windows))]
    let file = &scenario.program;
    let (Some(dir), Some(parent)) = (folder.file_name(), folder.parent()) else {
        panic!("contract: folder needs a name and parent");
    };
    let cmd = Cmd {
        cwd: Some(parent.to_owned()),
        stdin: b"rel\n".to_vec(),
        ..Cmd::new(Path::new(dir).join(&file))
    };
    assert_eq!(processes.run(&cmd, &PathEnv::default()).ok(),
        Some(Output { code: Some(scenario.exit_code), stdout: b"rel\n".to_vec(), stderr: Vec::new() }),
        "run: resolve subfolder from child cwd and echo stdin");

    let cmd = Cmd { cwd: Some(folder.to_owned()), ..Cmd::new(Path::new(".").join(file)) };
    assert_eq!(processes.run(&cmd, &PathEnv::default()).ok().and_then(|out| out.code),
        Some(scenario.exit_code), "run: dot resolves to child cwd");
    let missing = Path::new(".").join("no-such-program");
    let cmd = Cmd { cwd: Some(folder.to_owned()), ..Cmd::new(&missing) };
    assert!(matches!(processes.run(&cmd, &PathEnv::default()),
        Err(ProcError::NotFound { program }) if program == missing.as_os_str()),
        "run: NotFound must name the missing relative path");
}
