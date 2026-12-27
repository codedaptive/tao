// codechi:test zut
use super::read_rule_yaml;
use ports_fakes::FakeFiles;
use rules::RuleSetting;
use std::path::Path;

#[test]
fn read_rule_yaml_hard_link_setting() {
    let files = FakeFiles::new()
        .with_file("w/rules/names.yml", "id: names\n")
        .with_hard_link("w/other.yml", "w/rules/names.yml");
    for (settings, expected) in [
        (
            &[][..],
            Err("ast-grep rule names.yml has more than one hard link: cctao reads a rule YAML only when its folder holds the only link (override: ast_grep_rule_hard_linked)".into()),
        ),
        (&[RuleSetting::AstGrepRuleHardLinked][..], Ok("id: names\n".into())),
    ] {
        assert_eq!(read_rule_yaml(&files, Path::new("/w/rules"), "names.yml", settings), expected, "{settings:?}");
    }
}

#[test]
fn read_rule_yaml_reads_through_the_canonical_folder() {
    let files = FakeFiles::new()
        .with_file("w/rules/names.yml", "id: names\n")
        .with_link("w/alias", "rules")
        .with_folder("w/x");
    for folder in ["/w/rules", "/w/alias", "/w/x/../rules"] {
        assert_eq!(read_rule_yaml(&files, Path::new(folder), "names.yml", &[]), Ok("id: names\n".to_string()), "{folder}");
    }
}

#[test]
fn a_resolved_rule_file_can_fail_at_open() {
    use ports::FileError;
    for (label, error, expected) in [
        ("link", FileError::Link, "ast-grep rule names.yml changed while it was opened"),
        ("changed", FileError::Changed, "ast-grep rule names.yml changed while it was opened"),
        ("hard link", FileError::HardLinked,
            "ast-grep rule names.yml has more than one hard link: cctao reads a rule YAML only when its folder holds the only link (override: ast_grep_rule_hard_linked)"),
        ("folder unreadable", FileError::FolderUnreadable("/w".into()),
            "cannot read ast-grep rule names.yml: cannot open folder /w"),
        ("not a file", FileError::NotAFile, "ast-grep rule names.yml is not a regular file"),
        ("other", FileError::Other("permission denied".into()), "cannot read ast-grep rule names.yml: permission denied"),
    ] {
        let files = FakeFiles::new().with_file("w/names.yml", "id: names\n")
            .with_failing_call(ports_fakes::FilesOp::ReadSingleLink, 1, error);
        assert_eq!(read_rule_yaml(&files, Path::new("/w"), "names.yml", &[]), Err(expected.into()), "{label}");
    }
}
