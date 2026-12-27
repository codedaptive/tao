use crate::look_refusal::look_refusal;
use crate::look_why::LookWhy;

pub(crate) fn metadata_refusal(looked: &std::fs::Metadata, want_folder: bool) -> Option<LookWhy> {
    #[cfg(windows)]
    let attributes = std::os::windows::fs::MetadataExt::file_attributes(looked);
    #[cfg(not(windows))]
    let attributes = 0;
    look_refusal(want_folder, looked.file_type().is_symlink(), looked.is_dir(), looked.is_file(), attributes)
}
