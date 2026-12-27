// codechi:test zut

use crate::RuleFile;

#[test]
fn rule_file_refusal_overrides_cases() {
    let cases = [
        ("new file", RuleFile::new(".".into()), Vec::<String>::new()),
        (
            "name order",
            RuleFile { refusal_overrides: vec!["b".into(), "a".into()], ..RuleFile::new(".".into()) },
            vec!["a".into(), "b".into()],
        ),
    ];
    for (name, file, expected) in cases {
        assert_eq!(file.refusal_overrides(), expected, "{name}");
    }
}
