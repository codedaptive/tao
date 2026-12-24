pub(crate) fn look_refusal(
    want_folder: bool,
    is_symlink: bool,
    is_dir: bool,
    is_file: bool,
    attributes: u32,
) -> Option<&'static str> {
    if host::is_reparse_point(attributes) {
        return Some("is a reparse point");
    }
    if is_symlink {
        return Some("is a symbolic link");
    }
    if want_folder && !is_dir {
        return Some("is not a folder");
    }
    if !want_folder && !is_file {
        return Some("is not a file");
    }
    None
}
