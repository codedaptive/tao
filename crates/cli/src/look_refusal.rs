use crate::look_why::LookWhy;

pub(crate) fn look_refusal(
    want_folder: bool,
    is_symlink: bool,
    is_dir: bool,
    is_file: bool,
    attributes: u32,
) -> Option<LookWhy> {
    if host::is_reparse_point(attributes) {
        return Some(LookWhy::ReparsePoint);
    }
    if is_symlink {
        return Some(LookWhy::SymbolicLink);
    }
    if want_folder && !is_dir {
        return Some(LookWhy::NotAFolder);
    }
    if !want_folder && !is_file {
        return Some(LookWhy::NotAFile);
    }
    None
}
