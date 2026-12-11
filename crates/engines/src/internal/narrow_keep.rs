use crate::cargo_audit::CARGO_LOCK;
use crate::kept_by::kept_by;
use rules::Engine;
use std::ffi::OsStr;
use std::path::Path;

pub(crate) fn narrow_keep(engine: Engine) -> fn(&Path) -> bool {
    match engine {
        Engine::SwiftLint | Engine::Periphery => |path| path.extension() == Some(OsStr::new("swift")),
        Engine::GolangciLint => |path| path.extension() == Some(OsStr::new("go")),
        Engine::Rubocop => ruby_file,
        Engine::Eslint => eslint_file,
        Engine::CargoAudit => |path| path.file_name() == Some(OsStr::new(CARGO_LOCK)),
        _ => kept_by(engine),
    }
}

fn ruby_file(path: &Path) -> bool {
    matches!(path.file_name().and_then(OsStr::to_str), Some("Gemfile" | "Rakefile"))
        || matches!(path.extension().and_then(OsStr::to_str), Some("rb" | "rake" | "gemspec" | "ru"))
}

fn eslint_file(path: &Path) -> bool {
    matches!(
        path.extension().and_then(OsStr::to_str),
        Some("js" | "mjs" | "cjs" | "jsx" | "ts" | "mts" | "cts" | "tsx")
    )
}
