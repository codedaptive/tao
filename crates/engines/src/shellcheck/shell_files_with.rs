use super::{is_shell_shebang, shebang_line};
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
            let kept = if shell_extension { !names_another_interpreter(&bytes) } else { is_shell_shebang(&bytes) };
            kept.then(|| relative.to_path_buf())
        })
        .collect()
}

fn names_another_interpreter(head: &[u8]) -> bool {
    shebang_line(head)
        .and_then(|line| line.strip_prefix(b"#!"))
        .is_some_and(|rest| rest.iter().any(|byte| !byte.is_ascii_whitespace()))
        && !is_shell_shebang(head)
}
