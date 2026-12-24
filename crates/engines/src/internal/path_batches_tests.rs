// codechi:test zut
use super::path_batches;
use std::ffi::OsString;

#[test]
fn batches_preserve_order_and_respect_the_base_and_limit() {
    let huge = "a".repeat(32_766);
    let cases = [
        ("no paths", 0, vec![], vec![]),
        ("two paths exactly fit", 32_762, vec!["a", "b", "c"], vec![0..2, 2..3]),
        ("third path one unit over", 32_761, vec!["a", "b", "c"], vec![0..2, 2..3]),
        ("same paths with smaller base", 32_760, vec!["a", "b", "c"], vec![0..3]),
        ("oversized path before and after", 3, vec![huge.as_str(), "a", "b", huge.as_str()], vec![0..1, 1..3, 3..4]),
    ];
    for (name, base, paths, expected) in cases {
        let paths: Vec<OsString> = paths.into_iter().map(OsString::from).collect();
        assert_eq!(path_batches(base, &paths), expected, "{name}");
    }
}
