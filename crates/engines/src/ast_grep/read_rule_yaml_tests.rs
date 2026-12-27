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
fn read_rule_yaml_under_hard_link_setting() {
    let one = || FakeFiles::new().with_file("w/rules/names.yml", "id: names\n");
    for (label, files, check, expected) in [
        ("one link", one(), "names.yml", Ok("id: names\n".to_string())),
        (
            "link on the path",
            one().with_file("w/rules/real/names.yml", "id: nested\n").with_link("w/rules/sub", "real"),
            "sub/names.yml",
            Err("ast-grep rule sub/names.yml meets a link: cctao opens a rule YAML without following links (override: ast_grep_rule_through_links)".to_string()),
        ),
        (
            "unlinked while open",
            one().with_change_after(ports_fakes::FilesOp::ReadStillLinked, 1, "w/rules/names.yml", None),
            "names.yml",
            Err("ast-grep rule names.yml changed while it was opened".to_string()),
        ),
    ] {
        assert_eq!(
            read_rule_yaml(&files, Path::new("/w/rules"), check, &[RuleSetting::AstGrepRuleHardLinked]),
            expected,
            "{label}"
        );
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
