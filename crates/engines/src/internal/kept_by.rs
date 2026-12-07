//! `kept_by`: the file-type predicate of the files an engine checks.

use crate::clippy::is_rust_source;
use crate::engine_keep::engine_keep;
use crate::mypy::is_python_source;
use crate::ruff::is_ruff_file;
use crate::vulture::is_vulture_file;
use rules::Engine;
use std::path::Path;

/// The file-type predicate of `engine`'s checked files: `engine_keep`'s, else clippy's Rust sources, ruff's, pylint's
/// and vulture's default sets, else every file.
pub(crate) fn kept_by(engine: Engine) -> fn(&Path) -> bool {
    engine_keep(engine).unwrap_or(match engine {
        Engine::Clippy => is_rust_source,
        Engine::Ruff => is_ruff_file,
        Engine::Pylint => is_python_source,
        Engine::Vulture => is_vulture_file,
        _ => |_: &Path| true,
    })
}
