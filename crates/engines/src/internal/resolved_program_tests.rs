// codechi:test zut

use crate::fake_ports::fake_ports;
use crate::resolved_program::resolved_program;
use crate::EnginePorts;
use ports::{Output, PathEnv};
use ports_fakes::{FakeFiles, FakeProcesses};
use std::path::{Path, PathBuf};

#[test]
fn a_bare_name_is_searched_on_path_and_a_relative_path_is_joined_to_a_given_folder() {
    let bin = Path::new(if cfg!(windows) { r"C:\resolved-program\bin" } else { "/resolved-program/bin" });
    let env = PathEnv { path: Some(bin.into()), pathext: Some(".EXE".into()) };
    let installed = |name: &str| bin.join(if cfg!(windows) { format!("{name}.exe") } else { name.into() });
    let searched = |name: &str| bin.join(if cfg!(windows) { format!("{name}.EXE") } else { name.into() });
    let real = bin.parent().unwrap().join("real/pmd");
    let processes = ["pmd", "linked"].into_iter().fold(FakeProcesses::new(), |processes, name| {
        processes.with_program(installed(name), |_| Ok(Output { code: Some(0), stdout: vec![], stderr: vec![] }))
    });
    let files = FakeFiles::new().with_link(searched("linked"), "../real/pmd").with_file(&real, "");
    let ports = EnginePorts { processes: &processes, files: &files, env: &env, ..fake_ports() };
    for (program, cwd, expected) in [
        ("pmd", None, searched("pmd")),
        ("pmd", Some("one"), searched("pmd")),
        ("linked", None, real.clone()),
        ("absent", Some("one"), PathBuf::from("absent")),
        ("bin/pmd", None, PathBuf::from("bin/pmd")),
        ("bin/pmd", Some("one"), Path::new("one").join("bin/pmd")),
    ] {
        let found = resolved_program(PathBuf::from(program), cwd.map(Path::new), ports);
        assert_eq!(found, expected, "{program} in {cwd:?}");
    }
}
