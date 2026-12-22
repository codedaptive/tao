// codechi:test zut
//! Unit test for is_kotlin_source.rs: a `.kt` or `.kts` file is a source; other extensions, upper case and no extension
//! are not.

use super::is_kotlin_source;
use std::path::Path;

#[test]
fn is_kotlin_source_cases() {
    let rows = [
        ("kt", "src/A.kt", true),
        ("kts script", "build.gradle.kts", true),
        ("upper case", "A.KT", false),
        ("another extension after", "A.kt.txt", false),
        ("a longer extension", "A.ktx", false),
        ("no extension", "kt", false),
        ("another language", "A.java", false),
    ];
    for (label, path, expected) in rows {
        assert_eq!(is_kotlin_source(Path::new(path)), expected, "{label}");
    }
}
