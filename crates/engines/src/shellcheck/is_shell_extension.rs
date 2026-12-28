use std::ffi::OsStr;

const SHELL_EXTENSIONS: [&str; 4] = ["sh", "bash", "ksh", "dash"];

pub(crate) fn is_shell_extension(ext: &OsStr) -> bool {
    SHELL_EXTENSIONS.iter().any(|shell| ext == *shell)
}
