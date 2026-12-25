use ports::FileError;

pub(crate) fn ignore_unreadable_why(error: &FileError) -> String {
    format!(
        "`.gitleaksignore` in the rule's folder cannot be read ({error}), so cctao cannot tell whether it lists findings to ignore and reads no findings under it"
    )
}
