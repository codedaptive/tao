// codechi:test zut
//! Unit test for is_java_source.rs: a `.java` file is a source; other extensions, upper case and no extension are not.

use super::is_java_source;
use std::path::Path;

#[test]
fn is_java_source_cases() {
    let rows = [
        ("java", "src/A.java", true),
        ("upper case", "A.JAVA", false),
        ("compiled", "A.class", false),
        ("another extension after", "A.java.txt", false),
        ("no extension", "java", false),
        ("another language", "a.kt", false),
    ];
    for (label, path, expected) in rows {
        assert_eq!(is_java_source(Path::new(path)), expected, "{label}");
    }
}
