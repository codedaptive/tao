// codechi:test zut
use super::RuleFile;
use crate::{Engine, Exception, Kind, Rule};

#[test]
fn cut_to_kind() {
    let mut file = RuleFile::new("repo".into());
    file.exceptions.push(Exception::new("b", "test.py", "legacy", "owner"));
    let quality = |id: &str| Rule::new(id, Engine::Ruff, "x");
    let security = |id: &str| Rule { kind: Kind::Security, ..quality(id) };
    for (label, rules, inactive, active, aside) in [
        (
            "both in order",
            vec![quality("z"), security("b"), quality("a")],
            vec![quality("y"), security("c"), quality("d")],
            vec!["z", "a"],
            vec!["y", "d"],
        ),
        ("none", vec![security("b")], vec![security("c")], vec![], vec![]),
    ] {
        file.rules = rules;
        file.not_applicable_rules = inactive;
        let cut = file.cut_to_kind(Kind::Quality);
        assert_eq!(cut.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), active, "{label}");
        assert_eq!(cut.not_applicable_rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), aside, "{label}");
        assert_eq!(cut.folder, std::path::Path::new("repo"), "{label}");
        assert_eq!(cut.exceptions.len(), 1, "{label}");
    }
}
