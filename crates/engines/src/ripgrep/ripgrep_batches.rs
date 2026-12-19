use std::path::PathBuf;

pub(crate) const BUDGET: usize = 64 * 1024;

pub(crate) fn ripgrep_batches(files: &[PathBuf], budget: usize) -> Vec<&[PathBuf]> {
    let mut batches = Vec::new();
    let mut start = 0;
    let mut bytes = 0;
    for (i, file) in files.iter().enumerate() {
        let size = file.as_os_str().len();
        if i > start && bytes + size > budget {
            batches.push(&files[start..i]);
            start = i;
            bytes = 0;
        }
        bytes += size;
    }
    if start < files.len() {
        batches.push(&files[start..]);
    }
    batches
}
