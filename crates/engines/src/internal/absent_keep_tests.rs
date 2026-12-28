// codechi:test zut
use super::absent_keep::absent_keep;
use ports_fakes::FakeFiles;
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn absent_keep_cases() {
    let ruff = Rule::new("ruff", Engine::Ruff, "E711");
    let shell = Rule::new("shell", Engine::ShellCheck, "SC2086");
    let rust = Rule::new("own", Engine::AstGrep, "own.yml");
    let files = FakeFiles::new().with_file("w/own.yml", "id: own\nlanguage: rust\nrule:\n  pattern: $X.unwrap()\n");
    for (rule, path, expected) in [
        (&ruff, "a.py", true), (&ruff, "a.txt", false),
        (&shell, "x.sh", true), (&shell, "x.bash", true), (&shell, "x.ksh", true), (&shell, "x.dash", true),
        (&shell, "bin/run", false), (&shell, "x.py", false),
        (&rust, "a.rs", true), (&rust, "a.py", false), (&rust, ".hidden/a.rs", false),
    ] {
        assert_eq!(absent_keep(rule, Path::new("/w"), &files, &[])(Path::new(path)), expected, "{} {path}", rule.id);
    }
}
