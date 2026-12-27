// codechi:test zut
use super::RuleExtensions;

#[test]
fn rule_extensions_of_cases() {
    for (label, yaml, expected) in [
        ("rust", "language: rust", Some(vec!["rs"])),
        ("mixed case", "language: \"Rust\"", Some(vec!["rs"])),
        ("javascript", "language: javascript", Some(vec!["cjs", "js", "mjs", "jsx"])),
        (
            "two languages",
            "language: rust\n---\nlanguage: python",
            Some(vec!["rs", "py", "py3", "pyi", "bzl"]),
        ),
        (
            "leading marker",
            "---\nlanguage: rust\n--- # second rule\nlanguage: python",
            Some(vec!["rs", "py", "py3", "pyi", "bzl"]),
        ),
        ("duplicate language", "language: rust\n---\nlanguage: rust", Some(vec!["rs"])),
        ("comment after language", "language: rust\n---\n# note", Some(vec!["rs"])),
        ("blank after language", "language: rust\n---\n\n", Some(vec!["rs"])),
        ("not a marker", "language: rust\n---extra: value", Some(vec!["rs"])),
        ("comments only", " # comment\n---\n# end", None),
        ("no documents", "---\n---", None),
        ("missing language", "id: example", None),
        ("list language", "language: [rust]", None),
        ("nested language", "rule:\n  language: rust", None),
        ("unknown language", "language: mylang", None),
        ("invalid yaml", "language: rust\nrule: [", None),
        ("second unknown", "language: rust\n---\nlanguage: mylang", None),
        ("second missing language", "language: rust\n---\nid: example", None),
        ("second unreadable", "language: rust\n---\nlanguage: python\nrule: [", None),
    ] {
        assert_eq!(RuleExtensions::of(yaml), RuleExtensions(expected), "{label}");
    }
}
