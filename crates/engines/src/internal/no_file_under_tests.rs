//! Unit tests for no_file_under.rs: a rule's scope and its engine's file type against a listing and `only` paths written by
//! hand. The rules come from `RuleFile::parse` on in-memory text; nothing is read from disk.

use crate::no_file_under::no_file_under;
use rules::{RelPath, Rule, RuleFile};
use std::path::Path;

fn rule(engine: &str, check: &str, scope: &str) -> Rule {
    let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"{engine}\"\ncheck = \"{check}\"\n{scope}\nfix = \"f\"\n");
    RuleFile::parse(&text, Path::new(".")).unwrap().rules.remove(0)
}

fn paths(list: &[&str]) -> Vec<RelPath> {
    list.iter().map(|path| RelPath::new(path)).collect()
}

#[test]
fn no_file_under_cases() {
    let ruff = rule("ruff", "E711", "paths = [\"src/**\"]");
    let yaml = rule("yamllint", "truthy", "");
    let files = paths(&["src/a.py", "src/notes.txt", "srcx/b.py", "lib/c.py", "ci.yml"]);
    let cases: [(&str, &Rule, &[&str], bool); 8] = [
        ("no only: the whole folder", &ruff, &[], false),
        ("a file of the rule under a folder entry", &ruff, &["src"], false),
        ("a file entry naming the rule's file", &ruff, &["src/a.py"], false),
        ("only a file out of the rule's paths", &ruff, &["lib"], true),
        ("a look-alike folder is not under", &ruff, &["src/a"], true),
        ("only a file its engine does not check", &ruff, &["src/notes.txt"], true),
        ("an entry naming no listed file", &ruff, &["gone"], true),
        ("yamllint's YAML under the paths", &yaml, &["ci.yml", "lib"], false),
    ];
    for (label, rule, only, expected) in cases {
        assert_eq!(no_file_under(rule, &files, &paths(only)), expected, "{label}");
    }
}
