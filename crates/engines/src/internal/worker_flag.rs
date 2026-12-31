use crate::null_device::null_device;
use rules::Engine;

pub(crate) fn worker_flag(engine: Engine) -> Option<(&'static str, Option<&'static [&'static str]>)> {
    Some(match engine {
        Engine::AstGrep => ("--threads", Some(&["scan", "--custom-languages", "ignore", "--help"])),
        Engine::Ripgrep => ("--threads", None),
        Engine::GolangciLint => ("--concurrency", Some(&["run", "--help"])),
        Engine::Pylint => ("--jobs", Some(&[concat!("--rcfile=", null_device!()), "--help"])),
        Engine::Mypy => ("--num-workers", Some(&["--help"])),
        Engine::Pmd => ("--threads", Some(&["check", "--help"])),
        Engine::Eslint => ("--concurrency", Some(&["--help"])),
        Engine::Sqlfluff => ("--processes", Some(&["lint", "--help"])),
        _ => return None,
    })
}
