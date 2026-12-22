// codechi:test zut
use super::line_refs_pattern;

#[test]
fn extensions_are_literal_and_case_sensitive() {
    let pattern = line_refs_pattern(&["d.ts".into(), "c++".into()]);
    for (line, expected) in [
        ("x.d.ts:4", true), ("x.dXts:4", false), ("xd.ts:4", false),
        ("x.c++:2", true), ("x.cc:2", false), ("x.C++:2", false),
    ] {
        assert_eq!(pattern.is_match(line), expected, "{line}");
    }
}
