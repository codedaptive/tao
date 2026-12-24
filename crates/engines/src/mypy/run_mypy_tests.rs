// codechi:test zut
use super::{run_mypy, MYPY};
use crate::check_host::check_host;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::types::Stop;
use crate::EnginePorts;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn run_mypy_config_failures() {
    let folder = Path::new(FAKE_TOP);
    let repo = fake_copy(&["a.py"]);
    let source = || FakeFiles::new().with_file(folder.join("a.py"), "");
    let suppressed = "[mypy]\nignore_errors = True\n";
    for (config, files, name, token) in [
        (Some("own.ini"), source().with_file(folder.join("own.ini"), suppressed), "own.ini", "ignore_errors"),
        (Some("missing.ini"), source(), "missing.ini", "cannot be read"),
        (None, source().with_file(folder.join("mypy.ini"), suppressed)
            .with_failing_call(FilesOp::ResolveDir, 2, FileError::NotFound), "mypy.ini", "ignore_errors"),
    ] {
        let mut rule = Rule::new("types", Engine::Mypy, "assignment");
        rule.config = config.map(String::from);
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        check_host(ports, None, |host| {
            let result = run_mypy(&MYPY, &rule, folder, host);
            assert!(matches!(&result, Err(Stop::Failed { code: None, stderr })
                if stderr.contains(name) && stderr.contains(token)), "{name}: {result:?}");
        });
    }
}
