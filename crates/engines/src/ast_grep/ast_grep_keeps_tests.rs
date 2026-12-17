// codechi:test zut
use super::ast_grep_keeps;
use std::path::Path;

#[test]
fn ast_grep_keeps_cases() {
    let pair = "language: rust\n---\nlanguage: python";
    let leading = "---\nlanguage: rust\n--- # second rule\nlanguage: python";
    for (label, yaml, path, expected) in [
        ("rust source", "language: rust", "a.rs", true),
        ("rust readme", "language: rust", "README.md", false),
        ("mixed case", "language: \"Rust\"", "a.rs", true),
        ("rust alias", "language: rs", "a.rs", true),
        ("javascript source", "language: javascript", "a.js", true),
        ("javascript module", "language: javascript", "a.mjs", true),
        ("javascript commonjs", "language: javascript", "a.cjs", true),
        ("javascript jsx", "language: javascript", "a.jsx", true),
        ("javascript excludes ts", "language: javascript", "a.ts", false),
        ("javascript readme", "language: javascript", "README.md", false),
        ("typescript module", "language: typescript", "a.mts", true),
        ("typescript excludes tsx", "language: typescript", "a.tsx", false),
        ("tsx source", "language: tsx", "a.tsx", true),
        ("python stub", "language: python", "b.pyi", true),
        ("go alias", "language: golang", "main.go", true),
        ("unknown with rust source", "language: mylang", "a.rs", true),
        ("unknown with readme", "language: mylang", "README.md", true),
        ("two languages rust", pair, "a.rs", true),
        ("two languages python", pair, "b.py", true),
        ("two languages readme", pair, "README.md", false),
        ("leading marker rust", leading, "a.rs", true),
        ("leading marker python", leading, "b.py", true),
        ("leading marker readme", leading, "README.md", false),
        ("second unknown", "language: rust\n---\nlanguage: mylang", "README.md", true),
        ("second missing language", "language: rust\n---\nid: example", "README.md", true),
        ("second unreadable", "language: rust\n---\nlanguage: python\nrule: [", "README.md", true),
        ("no documents", "---\n---", "README.md", true),
        ("missing language", "id: example", "README.md", true),
        ("invalid yaml", "language: rust\nrule: [", "README.md", true),
        ("nested language", "rule:\n  language: rust", "README.md", true),
    ] {
        assert_eq!(ast_grep_keeps(yaml, Path::new(path)), expected, "{label}");
    }
}
