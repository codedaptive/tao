use crate::cargo_audit::CARGO_LOCK;
use crate::eslint::is_eslint_file;
use crate::kept_by::kept_by;
use crate::rubocop::is_rubocop_file;
use rules::Engine;
use std::ffi::OsStr;
use std::path::Path;

pub(crate) fn narrow_keep(engine: Engine) -> fn(&Path) -> bool {
    match engine {
        Engine::SwiftLint | Engine::Periphery => |path| path.extension() == Some(OsStr::new("swift")),
        Engine::GolangciLint => |path| path.extension() == Some(OsStr::new("go")),
        Engine::Rubocop => is_rubocop_file,
        Engine::Eslint => is_eslint_file,
        Engine::CargoAudit => |path| path.file_name() == Some(OsStr::new(CARGO_LOCK)),
        _ => kept_by(engine),
    }
}
