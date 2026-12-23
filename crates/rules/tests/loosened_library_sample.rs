// codechi:test zit
use rules::{loosened, RuleFile};
use std::path::Path;

#[test]
fn library_and_sample_changes_are_not_loosenings() {
    let own = "version = 1\n[[rule]]\nid = \"own-rule\"\nengine = \"clippy\"\ncheck = \"clippy::all\"\nfix = \"Fix it.\"\n";
    let set = "version = 1\nbaseline = [\"standard@1\"]\n[[override]]\nrule = \"tm-rust-dead-code\"\n";
    let cases = [
        ("library added", own, "", "library = \"BitmapKit\"\n"),
        ("library changed", own, "library = \"A\"\n", "library = \"B\"\n"),
        ("library removed", own, "library = \"BitmapKit\"\n", ""),
        ("sample added", own, "", "sample = \"Sources/Core/Order.swift\"\n"),
        (
            "sample changed",
            own,
            "sample = \"Sources/Core/Order.swift\"\n",
            "sample = \"https://example.com/sample\"\n",
        ),
        ("sample removed", own, "sample = \"https://example.com/sample\"\n", ""),
        ("override library added", set, "", "library = \"BitmapKit\"\n"),
        ("override sample added", set, "", "sample = \"Sources/Core/Order.swift\"\n"),
    ];
    let mut failures = Vec::new();
    for (name, prefix, base_key, head_key) in cases {
        let base = RuleFile::parse(&format!("{prefix}{base_key}"), Path::new("."));
        let head = RuleFile::parse(&format!("{prefix}{head_key}"), Path::new("."));
        match (base, head) {
            (Ok(base), Ok(head)) => {
                let found = loosened(&base, &head);
                if !found.is_empty() {
                    failures.push(format!("{name}: unexpected loosenings: {found:?}"));
                }
            }
            (base, head) => failures.push(format!("{name}: base problems: {:?}; head problems: {:?}", base.err(), head.err())),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
