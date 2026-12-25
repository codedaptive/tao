// codechi:test zut
use super::ignore_unreadable_why;
use ports::FileError;

#[test]
fn ignore_unreadable_why_cases() {
    for (error, expected) in [
        (
            FileError::Other("permission denied".into()),
            "`.gitleaksignore` in the rule's folder cannot be read (permission denied), so cctao cannot tell whether it lists findings to ignore and reads no findings under it",
        ),
        (
            FileError::NotText,
            "`.gitleaksignore` in the rule's folder cannot be read (not UTF-8 text), so cctao cannot tell whether it lists findings to ignore and reads no findings under it",
        ),
        (
            FileError::NotAFile,
            "`.gitleaksignore` in the rule's folder cannot be read (not a regular file), so cctao cannot tell whether it lists findings to ignore and reads no findings under it",
        ),
    ] {
        assert_eq!(ignore_unreadable_why(&error), expected, "{error}");
    }
}
