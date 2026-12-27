// codechi:test zut
use super::rule_yaml_why;
use ports::FileError;

#[test]
fn rule_yaml_why_cases() {
    for (label, error, expected) in [
        ("not found", FileError::NotFound, "cannot read ast-grep rule r.yml: no such file or folder"),
        ("not text", FileError::NotText, "cannot read ast-grep rule r.yml: not UTF-8 text"),
        ("not a file", FileError::NotAFile, "ast-grep rule r.yml is not a regular file"),
        ("not a folder", FileError::NotAFolder, "ast-grep rule r.yml changed while it was opened"),
        ("link", FileError::Link, "ast-grep rule r.yml changed while it was opened"),
        ("outside", FileError::Outside, "ast-grep rule r.yml is outside the rule file's folder (override: ast_grep_rule_outside_folder)"),
        ("exists", FileError::Exists, "cannot read ast-grep rule r.yml: already exists"),
        ("changed", FileError::Changed, "ast-grep rule r.yml changed while it was opened"),
        ("hard link", FileError::HardLinked, "ast-grep rule r.yml has more than one hard link: cctao reads a rule YAML only when its folder holds the only link (override: ast_grep_rule_hard_linked)"),
        ("folder unreadable", FileError::FolderUnreadable("/w".into()), "cannot read ast-grep rule r.yml: cannot open folder /w"),
        ("other", FileError::Other("something failed".into()), "cannot read ast-grep rule r.yml: something failed"),
    ] {
        assert_eq!(rule_yaml_why(error, "r.yml"), expected, "{label}");
    }
}
