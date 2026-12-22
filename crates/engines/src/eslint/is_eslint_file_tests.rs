// codechi:test zut
use super::is_eslint_file;
use std::path::Path;

#[test]
fn is_eslint_file_cases() {
    for (file, expected) in [
        ("a.js", true),
        ("a.mjs", true),
        ("a.cjs", true),
        ("a.jsx", true),
        ("a.ts", true),
        ("a.mts", true),
        ("a.cts", true),
        ("a.tsx", true),
        ("README.md", false),
    ] {
        assert_eq!(is_eslint_file(Path::new(file)), expected, "{file}");
    }
}
