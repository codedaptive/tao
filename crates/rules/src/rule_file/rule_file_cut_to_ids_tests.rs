// codechi:test zut
use super::RuleFile;
use crate::{Engine, Exception, Rule};

#[test]
fn cut_to_ids() {
    let mut file = RuleFile::new("repo".into());
    file.owner = Some("repo".into());
    let rule = |id: &str| Rule::new(id, Engine::Ruff, "E1");
    file.rules = vec![rule("z"), rule("b"), rule("a")];
    file.not_applicable_rules = vec![rule("aside"), rule("other")];
    file.exceptions.push(Exception::new("b", "test.py", "legacy", "owner"));
    for (label, ids, kept, missing) in [
        ("file order", vec!["a", "z"], vec!["z", "a"], vec![]),
        ("unknown once", vec!["y", "b", "c", "y"], vec!["b"], vec!["y", "c"]),
        ("aside only", vec!["aside"], vec![], vec!["aside"]),
        ("empty", vec![], vec![], vec![]),
    ] {
        let (cut, unknown) = file.cut_to_ids(&ids.into_iter().map(String::from).collect::<Vec<_>>());
        assert_eq!(cut.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), kept, "{label}");
        assert_eq!(unknown, missing, "{label}");
        let aside: Vec<_> = cut.not_applicable_rules.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(aside, ["aside", "other"], "{label}");
        assert_eq!(cut.folder, std::path::Path::new("repo"), "{label}");
        assert_eq!(cut.owner, Some("repo".to_string()), "{label}");
        assert_eq!(cut.exceptions, [Exception::new("b", "test.py", "legacy", "owner")], "{label}");
    }
}
