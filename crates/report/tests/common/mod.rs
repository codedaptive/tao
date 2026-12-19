pub mod git_repo;

use rules::{Engine, Finding, Kind, RelPath, Severity};

pub fn finding(path: &str, line: u32) -> Finding {
    Finding::new(
        "r",
        (Engine::Clippy, Kind::Quality, Severity::Error),
        RelPath::new(path),
        line,
        None,
        "violation",
        "fix",
    )
}
