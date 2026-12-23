// codechi:test zut
//! Unit tests for check_globs.rs.

use super::check_globs::check_globs;

#[test]
fn good_globs_are_kept_and_a_bad_one_is_a_problem_at_its_string() {
    let text = "0123456789\n\"src/[a.rs\"";
    let globs = vec![("ok/**".to_string(), 0), ("src/[a.rs".to_string(), 11), ("**/*.rs".to_string(), 0)];
    let mut out = Vec::new();
    assert_eq!(check_globs(text, "rule \"r\"", &globs, &mut out), vec!["ok/**".to_string(), "**/*.rs".to_string()]);
    assert_eq!(out.len(), 1);
    assert_eq!((out[0].line, out[0].col), (2, 1));
    assert!(out[0].what.starts_with("rule \"r\": bad glob \"src/[a.rs\": "), "{}", out[0].what);
}

#[test]
fn each_invalid_glob_is_reported_at_its_string() {
    let globs = [("a[".into(), 0), ("b[".into(), 6)];
    let mut out = Vec::new();
    assert!(check_globs("\"a[\"\n \"b[\"", "[[rule]]", &globs, &mut out).is_empty());
    assert_eq!(out.len(), 2);
    assert_eq!((out[0].line, out[0].col), (1, 1));
    assert_eq!((out[1].line, out[1].col), (2, 2));
    assert!(out[0].what.starts_with("[[rule]]: bad glob \"a[\": "));
    assert!(out[1].what.starts_with("[[rule]]: bad glob \"b[\": "));
}
