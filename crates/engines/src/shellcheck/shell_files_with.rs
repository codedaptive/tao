use super::is_shell_shebang;
use std::path::{Path, PathBuf};

const SHELL_EXTENSIONS: [&str; 4] = ["sh", "bash", "ksh", "dash"];

pub(crate) fn shell_files_with(
    folder: &Path,
    top: &Path,
    listed: &[PathBuf],
    regular: &dyn Fn(&Path) -> bool,
    head: &dyn Fn(&Path) -> Option<Vec<u8>>,
) -> Vec<PathBuf> {
    listed
        .iter()
        .filter_map(|path| {
            let full = top.join(path);
            let relative = full.strip_prefix(folder).ok()?;
            if !regular(&full) {
                return None;
            }
            let shell_extension = match relative.extension() {
                Some(ext) if SHELL_EXTENSIONS.iter().any(|shell| ext == *shell) => true,
                Some(_) => return None,
                None => false,
            };
            let bytes = head(&full)?;
            (shell_extension && !bytes.starts_with(b"#!") || is_shell_shebang(&bytes)).then(|| relative.to_path_buf())
        })
        .collect()
}
