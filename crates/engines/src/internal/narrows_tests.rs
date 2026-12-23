// codechi:test zut
//! ZUT for narrows.rs: rules written by hand, against the registry's entries; each row's expected value is written by
//! hand: an engine it narrows, a check that runs apart, count mode, an engine that
//! cannot, gitleaks with no path holding settings of its own (the folder does not exist, so nothing is read).

use crate::narrows::narrows;
use ports_fakes::FakeFiles;
use rules::{RelPath, RuleFile};
use std::path::Path;

#[test]
fn narrows_cases() {
    let cases = [
        ("ruff narrows", "ruff", "E711", "", true),
        ("pylint narrows", "pylint", "C0121", "", true),
        ("pylint duplicate code runs apart", "pylint", "R0801", "", false),
        ("pylint cyclic import runs apart", "pylint", "cyclic-import", "", false),
        ("ast-grep narrows", "ast-grep", "names.yml", "", true),
        ("ast-grep count mode", "ast-grep", "names.yml", "params = { count = \"setup-vs-tests\" }", false),
        ("pmd narrows by its file list", "pmd", "category/java/bestpractices.xml/UnusedPrivateField", "", true),
        ("phpstan cannot", "phpstan", "5", "", false),
        ("swiftlint cannot", "swiftlint", "force_cast", "", false),
        ("vulture cannot", "vulture", "unused-function", "", false),
        ("gitleaks narrows", "gitleaks", "aws-access-token", "", true),
    ];
    for (label, engine, check, extra, expected) in cases {
        let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"{engine}\"\ncheck = \"{check}\"\n{extra}\nfix = \"f\"\n");
        let rule = RuleFile::parse(&text, Path::new(".")).unwrap().rules.remove(0);
        let given = [RelPath::new("sub"), RelPath::new("inside.txt")];
        assert_eq!(narrows(&rule, Ok(Path::new("/engines-zut-no-such-folder")), &given, &FakeFiles::new()), expected, "{label}");
    }
}
