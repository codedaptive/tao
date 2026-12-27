use std::path::PathBuf;

pub struct MeasuredBinary {
    pub path: PathBuf,
    pub version: String,
    pub commit: String,
}
