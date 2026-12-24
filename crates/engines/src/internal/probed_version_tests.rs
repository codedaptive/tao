// codechi:test zut
use crate::fake_ports::fake_ports;
use crate::{version_in, EnginePorts};
use ports::{Output, PathEnv};
use ports_fakes::FakeProcesses;
use rules::Engine;
use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;

#[test]
fn independent_ports_probe_their_own_versions() {
    let bin = Path::new(if cfg!(windows) { r"C:\probe-memo-test\bin" } else { "/probe-memo-test/bin" });
    let env = PathEnv { path: Some(bin.into()), pathext: Some(".EXE".into()) };
    let program = bin.join(if cfg!(windows) { "ruff.exe" } else { "ruff" });
    let mut actual = Vec::new();
    for (first_output, second_output) in [
        ("ruff 0.1.0", "ruff 0.2.0"),
        ("no version", "ruff 0.3.0"),
    ] {
        let first_calls = Rc::new(Cell::new(0));
        let second_calls = Rc::new(Cell::new(0));
        let first_count = Rc::clone(&first_calls);
        let second_count = Rc::clone(&second_calls);
        let first = FakeProcesses::new().with_program(&program, move |_| {
            first_count.set(first_count.get() + 1);
            Ok(Output { code: Some(0), stdout: first_output.as_bytes().to_vec(), stderr: vec![] })
        });
        let second = FakeProcesses::new().with_program(&program, move |_| {
            second_count.set(second_count.get() + 1);
            Ok(Output { code: Some(0), stdout: second_output.as_bytes().to_vec(), stderr: vec![] })
        });
        let first_ports = EnginePorts { processes: &first, env: &env, ..fake_ports() };
        let second_ports = EnginePorts { processes: &second, env: &env, ..fake_ports() };
        actual.push((
            version_in(Engine::Ruff, bin, first_ports),
            version_in(Engine::Ruff, bin, second_ports),
            first_calls.get(),
            second_calls.get(),
        ));
    }
    assert_eq!(actual, [
        (Some("0.1.0".into()), Some("0.2.0".into()), 1, 1),
        (None, Some("0.3.0".into()), 1, 1),
    ]);
}

#[test]
fn probed_version_keys_the_unresolved_path_when_lookup_or_canonicalization_fails() {
    use crate::ProbeMemo;
    use ports::FileError;
    use ports_fakes::{FakeFiles, FilesOp};
    use std::path::PathBuf;

    let bin = Path::new(if cfg!(windows) { r"C:\probe-memo-test\bin" } else { "/probe-memo-test/bin" });
    let env = PathEnv { path: Some(bin.into()), pathext: Some(".EXE".into()) };
    let program = bin.join(if cfg!(windows) { "ruff.exe" } else { "ruff" });
    let found = bin.join(if cfg!(windows) { "ruff.EXE" } else { "ruff" });
    let real = bin.parent().unwrap().join("real/ruff");
    let files = || FakeFiles::new().with_link(&found, "../real/ruff").with_file(&real, "");
    for (label, env, f, expected_path, expected_version) in [
        ("resolved", env.clone(), files(), real.clone(), Some("0.1.0")),
        (
            "canonicalization fails",
            env,
            files().with_failing_call(FilesOp::ResolveFile, 1, FileError::NotFound),
            found.clone(),
            Some("0.1.0"),
        ),
        ("lookup fails", PathEnv::default(), files(), PathBuf::from("ruff"), None),
    ] {
        let p = FakeProcesses::new().with_program(&program, |_| {
            Ok(Output { code: Some(0), stdout: b"ruff 0.1.0".to_vec(), stderr: vec![] })
        });
        let memo = ProbeMemo::default();
        let ports = EnginePorts { processes: &p, files: &f, env: &env, memo: &memo, ..fake_ports() };
        let version = crate::check_host::check_host(ports, None, |host| {
            crate::probed_version::probed_version(crate::entry_of::entry_of(Engine::Ruff), bin, host)
        });
        let keys: Vec<_> = memo.probed.lock().unwrap().keys().cloned().collect();
        assert_eq!(keys, [(Engine::Ruff, expected_path)], "{label}");
        assert_eq!(version.as_deref(), expected_version, "{label}");
    }
}
