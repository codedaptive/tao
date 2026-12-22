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
