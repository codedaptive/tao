use super::engine_union::engine_union;

#[test]
fn intervals_count_each_millisecond_once_and_names_are_sorted_and_distinct() {
    for (log, ms, names) in [
        ("ruff\t2\t3\nruff\t1\t5\nruff\t4\t4.5", 4000.0, vec!["ruff"]),
        ("ruff\t2\t4\nast-grep\t1\t2.5", 3000.0, vec!["ast-grep", "ruff"]),
        ("ruff\t1\t1.25\n\nruff\t2\t2.5\n", 750.0, vec!["ruff"]),
        ("ruff\t1\t2\nruff\t2\t3", 2000.0, vec!["ruff"]),
        ("", 0.0, vec![]),
    ] {
        let (duration, programs) = engine_union(log);
        assert_eq!(duration, ms, "{log:?}");
        assert_eq!(programs, names, "{log:?}");
    }
}
