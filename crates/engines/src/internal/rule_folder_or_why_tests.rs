// codechi:test zut
use crate::fake_top::FAKE_TOP;
use crate::rule_folder_or_why::rule_folder_or_why;
use ports::FileError;
use ports_fakes::FakeFiles;
use rules::RuleFile;
use std::path::Path;

#[test]
fn rule_folder_or_why_cases() {
    let top = Path::new(FAKE_TOP);
    let files = FakeFiles::new().with_file(top.join("config"), b"").with_folder(top.join("rules"));
    for (folder, expected) in [
        ("config", Err(format!("cannot resolve the rule file's folder {}: {}", top.join("config").display(), FileError::NotAFolder))),
        ("missing", Err(format!("cannot resolve the rule file's folder {}: {}", top.join("missing").display(), FileError::NotFound))),
        ("rules", Ok(top.join("rules"))),
    ] {
        assert_eq!(rule_folder_or_why(&RuleFile::new(folder.into()), top, &files), expected, "{folder}");
    }
}

#[test]
fn rule_folder_or_why_nested_missing() {
    let repo = Path::new(if cfg!(windows) { r"C:\work" } else { "/work" });
    let expected = if cfg!(windows) {
        r"cannot resolve the rule file's folder C:\work\a\b: no such file or folder"
    } else {
        "cannot resolve the rule file's folder /work/a/b: no such file or folder"
    };
    assert_eq!(rule_folder_or_why(&RuleFile::new("a/b".into()), repo, &FakeFiles::new()), Err(expected.into()));
}
