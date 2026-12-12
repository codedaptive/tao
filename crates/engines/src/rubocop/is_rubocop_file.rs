use std::ffi::OsStr;
use std::path::Path;

pub(crate) fn is_rubocop_file(path: &Path) -> bool {
    matches!(path.file_name().and_then(OsStr::to_str), Some("Gemfile" | "Rakefile"))
        || matches!(path.extension().and_then(OsStr::to_str), Some("rb" | "rake" | "gemspec" | "ru"))
}
