// codechi:test zut
use super::RuleFile;
use crate::{Engine::{Clippy, Ruff, SwiftLint}, Rule};

#[test]
fn engines() {
    for (label, input, aside, expected) in [
        ("first naming", vec![Ruff, Clippy, Ruff], vec![], vec![Ruff, Clippy]),
        ("empty", vec![], vec![], vec![]),
        ("aside excluded", vec![Ruff], vec![Rule::new("aside", SwiftLint, "y")], vec![Ruff]),
    ] {
        let mut file = RuleFile::new(".".into());
        file.rules = input.into_iter().map(|engine| Rule::new("r", engine, "x")).collect();
        file.not_applicable_rules = aside;
        assert_eq!(file.engines(), expected, "{label}");
    }
}
