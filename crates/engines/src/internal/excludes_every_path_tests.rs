// codechi:test zut
use crate::excludes_every_path::excludes_every_path;
use rules::RuleFile;
use std::path::Path;

#[test]
fn excludes_every_path_cases() {
    for (exclude, expected) in [
        ("['**']", true),
        ("['**/**']", true),
        ("['**/*']", true),
        ("['src/**', '**', '*.rs']", true),
        ("['src/**', '**/**', '*.rs']", true),
        ("['src/**', '**/*', '*.rs']", true),
        ("['*']", false),
        ("['**/*.rs']", false),
        ("['src/**']", false),
        ("['']", false),
        ("[]", false),
    ] {
        let text = format!("version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\nexclude = {exclude}\n");
        let file = RuleFile::parse(&text, Path::new(".")).unwrap();
        assert_eq!(excludes_every_path(&file.rules[0]), expected, "exclude = {exclude}");
    }
}
