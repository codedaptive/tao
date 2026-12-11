use super::Skipped;
use rules::{Engine, RelPath};

#[test]
fn skipped_equality_includes_the_path() {
    let entry = Skipped {
        rule: "r".into(),
        engine: Engine::ShellCheck,
        path: RelPath::new("a.sh"),
        why: "parse error".into(),
    };
    let mut copy = entry.clone();
    assert_eq!(copy, entry);
    copy.path = RelPath::new("b.sh");
    assert_ne!(copy, entry);
}
