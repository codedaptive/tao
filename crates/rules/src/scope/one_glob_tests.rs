// codechi:test zut
use super::one_glob;

#[test]
fn one_glob_respects_separators_and_names_bad_globs() {
    let matcher = one_glob("src/*.rs").unwrap().compile_matcher();
    for (path, expected) in [("src/a.rs", true), ("src/a/b.rs", false)] {
        assert_eq!(matcher.is_match(path), expected, "{path}");
    }
    let err = one_glob("a[").unwrap_err();
    assert!(err.starts_with("bad glob \"a[\": "), "{err}");
}
