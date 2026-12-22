use crate::joined_parts::joined_parts;
use std::path::Path;

pub(crate) fn native_absolute(slashed: &str) -> String {
    joined_parts(Path::new(if cfg!(windows) { "C:\\" } else { "/" }), slashed).display().to_string()
}
