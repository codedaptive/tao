// codechi:test zut
use super::rule_yaml_path;
use ports_fakes::FakeFiles;
use rules::RuleSetting;
use std::path::{Path, PathBuf};

#[test]
fn rule_yaml_path_cases() {
    let files = FakeFiles::new()
        .with_file("w/rules/names.yml", b"")
        .with_folder("w/rules/sub")
        .with_link("w/rules/ln", "sub")
        .with_link("w/alias", "rules")
        .with_folder("w/x");
    let outside = FakeFiles::new()
        .with_file("w/outside.yml", b"")
        .with_link("w/rules/names.yml", "../outside.yml");
    let linked_folder = FakeFiles::new()
        .with_file("w/rules/real/names.yml", b"")
        .with_link("w/rules/sub", "real");
    let linked_file = FakeFiles::new()
        .with_file("w/rules/real/names.yml", b"")
        .with_link("w/rules/link.yml", "real/names.yml");
    let climbed = FakeFiles::new()
        .with_folder("w/rules")
        .with_file("w/other/x.yml", b"")
        .with_link("w/alias", "other");
    let w = PathBuf::from(if cfg!(windows) { r"C:\w" } else { "/w" });
    let absolute = if cfg!(windows) { r"C:\w\outside.yml" } else { "/w/outside.yml" };
    let names = (w.join("rules"), w.join("rules/names.yml"));
    let external = (w.clone(), w.join("outside.yml"));
    let unset: &[RuleSetting] = &[];
    let allow_outside: &[RuleSetting] = &[RuleSetting::AstGrepRuleOutsideFolder];
    let through: &[RuleSetting] = &[RuleSetting::AstGrepRuleThroughLinks];
    let both: &[RuleSetting] = &[RuleSetting::AstGrepRuleThroughLinks, RuleSetting::AstGrepRuleOutsideFolder];
    let climb_error = "ast-grep rule ../outside.yml is outside the rule file's folder (override: ast_grep_rule_outside_folder)";
    for (tree, folder, check, settings, expected) in [
        (&files, "/w/alias", "names.yml", unset, Ok(names.clone())),
        (&files, "/w/x/../rules", "names.yml", unset, Ok(names.clone())),
        (&files, "/w/rules", "names.yml", unset, Ok(names.clone())),
        (&files, "/w/rules", "sub/../names.yml", unset, Ok(names.clone())),
        (&files, "/w/rules", "ln/../names.yml", unset, Ok(names.clone())),
        (&files, "/w/rules", "names.yml/", unset, Err("ast-grep rule names.yml/ is not a regular file".into())),
        (&files, "/w/rules", "../outside.yml", unset, Err(climb_error.into())),
        (
            &outside, "/w/rules", "names.yml", unset,
            Err("ast-grep rule names.yml meets a link: cctao opens a rule YAML without following links (override: ast_grep_rule_through_links)".into()),
        ),
        (
            &linked_folder, "/w/rules", "sub/names.yml", unset,
            Err("ast-grep rule sub/names.yml meets a link: cctao opens a rule YAML without following links (override: ast_grep_rule_through_links)".into()),
        ),
        (
            &files, "/w/rules", "missing.yml", unset,
            Err("cannot read ast-grep rule missing.yml: no such file or folder".into()),
        ),
        (&outside, "/w/rules", "../outside.yml", allow_outside, Ok(external.clone())),
        (&outside, "/w/rules", absolute, allow_outside, Ok(external.clone())),
        (&files, "/w/rules", "../rules/names.yml", allow_outside, Ok(names)),
        (
            &outside, "/w/rules", "../rules/names.yml", allow_outside,
            Err("ast-grep rule ../rules/names.yml meets a link: cctao opens a rule YAML without following links (override: ast_grep_rule_through_links)".into()),
        ),
        (
            &linked_folder, "/w/rules", "../rules/sub/names.yml", allow_outside,
            Err("ast-grep rule ../rules/sub/names.yml meets a link: cctao opens a rule YAML without following links (override: ast_grep_rule_through_links)".into()),
        ),
        (&climbed, "/w/rules", "../alias/x.yml", allow_outside, Ok((w.join("other"), w.join("other/x.yml")))),
        (&linked_file, "/w/rules", "link.yml", through, Ok((w.join("rules/real"), w.join("rules/real/names.yml")))),
        (
            &outside, "/w/rules", "names.yml", through,
            Err("ast-grep rule names.yml is outside the rule file's folder (override: ast_grep_rule_outside_folder)".into()),
        ),
        (&outside, "/w/rules", "names.yml", both, Ok(external)),
        (&outside, "/w/rules", "../outside.yml", through, Err(climb_error.into())),
    ] {
        assert_eq!(rule_yaml_path(tree, Path::new(folder), check, settings), expected, "{folder}/{check} {settings:?}");
    }
}
