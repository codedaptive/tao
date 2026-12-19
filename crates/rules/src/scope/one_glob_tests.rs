// codechi:test zut
use super::one_glob;

#[test]
fn one_glob_names_bad_globs() {
    let err = one_glob("a[").unwrap_err();
    assert!(err.starts_with("bad glob \"a[\": "), "{err}");
}
