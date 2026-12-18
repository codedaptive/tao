// codechi:test zit
use crate::entry::TempDir;
use crate::no_file_under::no_file_under;
use rules::{Engine, RelPath, Rule};

#[cfg(unix)]
#[test]
fn unreadable_yaml_keeps_candidates_eligible() {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    let temp = TempDir::write("unreadable", "own.yml", "id: own\nlanguage: rust\nrule:\n  pattern: $X.unwrap()\n").unwrap();
    let rule = Rule::new("own", Engine::AstGrep, "own.yml");
    let yaml = temp.path.join("own.yml");
    let original = fs::metadata(&yaml).unwrap().permissions();
    fs::write(temp.path.join("a.py"), "pass\n").unwrap();
    let files = [RelPath::new("a.py")];
    for (mode, expected) in [(0o600, true), (0o000, false)] {
        fs::set_permissions(&yaml, fs::Permissions::from_mode(mode)).unwrap();
        let readable = fs::File::open(&yaml).is_ok();
        let actual = no_file_under(&rule, &files, None, &files, Some(&temp.path));
        fs::set_permissions(&yaml, original.clone()).unwrap();
        if mode == 0 && readable {
            eprintln!("Skipping unreadable YAML row: own.yml is still readable with mode 000");
            continue;
        }
        assert_eq!(actual, expected, "YAML mode {mode:03o}");
    }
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
