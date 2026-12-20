// codechi:test zit
use crate::entry::TempDir;
use crate::no_file_under::no_file_under;
use rules::{Engine, RelPath, Rule};

#[test]
fn unreadable_yaml_keeps_candidates_eligible() {
    use std::fs;

    let temp = TempDir::write("unreadable", "own.yml", "id: own\nlanguage: rust\nrule:\n  pattern: $X.unwrap()\n").unwrap();
    let rule = Rule::new("own", Engine::AstGrep, "own.yml");
    fs::write(temp.path.join("a.py"), "pass\n").unwrap();
    let files = [RelPath::new("a.py")];
    assert!(no_file_under(&rule, &files, None, &files, Some(&temp.path)));

    let yaml = temp.path.join("own.yml");
    fs::remove_file(&yaml).unwrap();
    fs::create_dir(&yaml).unwrap();
    assert!(!no_file_under(&rule, &files, None, &files, Some(&temp.path)));
}

#[test]
fn repository_yaml_limits_selected_files() {
    let temp = TempDir::write("selection", "own.yml", "id: own\nlanguage: rust\nrule:\n  pattern: $X.unwrap()\n").unwrap();
    let rule = Rule::new("own", Engine::AstGrep, "own.yml");
    let files = [RelPath::new("a.rs"), RelPath::new("a.py")];
    for (only, expected) in [("a.py", true), ("a.rs", false)] {
        assert_eq!(no_file_under(&rule, &files, None, &[RelPath::new(only)], Some(&temp.path)), expected, "{only}");
    }
}
