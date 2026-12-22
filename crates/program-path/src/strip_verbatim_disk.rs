use std::path::{Path, PathBuf};

pub fn strip_verbatim_disk(path: &Path) -> PathBuf {
    match path.to_str().and_then(|text| text.strip_prefix(r"\\?\")) {
        Some(rest) if matches!(rest.as_bytes(), [letter, b':', b'\\', ..] if letter.is_ascii_alphabetic()) => rest.into(),
        _ => path.into(),
    }
}
