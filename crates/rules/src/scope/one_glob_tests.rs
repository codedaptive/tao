// codechi:test zut
use super::one_glob;

#[test]
fn a_good_glob_builds_with_star_kept_inside_one_component() {
    let m = one_glob("src/*.rs").unwrap().compile_matcher();
    assert!(m.is_match("src/a.rs"));
    assert!(!m.is_match("src/a/b.rs"));
}

#[test]
fn one_glob_names_bad_globs() {
    let err = one_glob("a[").unwrap_err();
    assert!(err.starts_with("bad glob \"a[\": "), "{err}");
}
